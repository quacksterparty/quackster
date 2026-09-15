//! Linear gamemode presets — Classic / Blitz / Survival (v1).
//!
//! ADR 0005 keeps the runtime on a single `LinearState` and composes the
//! preset's `LinearRules` + `ScoringMode` into the same `LinearGame` shape
//! that an author hand-rolling a non-preset config would write. The
//! `data/games/presets/*.yaml` files are the source of truth; this enum is
//! the Rust-side mirror for the API edge to surface preset tiles.
//!
//! Millionaire is deferred to v2 (ADR 0005 §Defer to v2).

use serde::{Deserialize, Serialize};

use crate::data::{AdvancePolicy, LinearRules, Lives, ScoringMode, SpeedBonus, SpeedBonusCurve};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export, export_to = "GameConfigs.ts"))]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)] // Phase 2 ships the enum + YAMLs; Phase 6 wires the API edge.
pub enum LinearPreset {
    Classic,
    Blitz,
    Survival,
}

#[allow(dead_code)] // Phase 2 ships the enum + YAMLs; Phase 6 wires the API edge.
impl LinearPreset {
    pub const fn rules(self) -> LinearRules {
        LinearRules {
            lives: self.lives(),
            advance_policy: AdvancePolicy::AllSubmitted,
        }
    }

    pub const fn scoring(self) -> ScoringMode {
        match self {
            Self::Classic => ScoringMode::AllGrade,
            Self::Blitz => ScoringMode::SpeedBonus(SpeedBonus {
                base: 500,
                max_bonus: 500,
                curve: SpeedBonusCurve::Linear,
            }),
            Self::Survival => ScoringMode::AllGrade,
        }
    }

    pub const fn mode_name(self) -> &'static str {
        "linear"
    }

    const fn lives(self) -> Lives {
        match self {
            Self::Classic | Self::Blitz => Lives::Infinite,
            Self::Survival => Lives::Count { count: 3 },
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "classic" => Some(Self::Classic),
            "blitz" => Some(Self::Blitz),
            "survival" => Some(Self::Survival),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_match_spec() {
        let classic = LinearPreset::Classic.rules();
        assert_eq!(classic.lives, Lives::Infinite);
        assert_eq!(classic.advance_policy, AdvancePolicy::AllSubmitted);

        let blitz = LinearPreset::Blitz.rules();
        assert_eq!(blitz.lives, Lives::Infinite);
        assert_eq!(blitz.advance_policy, AdvancePolicy::AllSubmitted);

        let survival = LinearPreset::Survival.rules();
        assert_eq!(survival.lives, Lives::Count { count: 3 });
        assert_eq!(survival.advance_policy, AdvancePolicy::AllSubmitted);
    }

    #[test]
    fn scoring_matches_spec() {
        assert_eq!(LinearPreset::Classic.scoring(), ScoringMode::AllGrade);
        assert_eq!(LinearPreset::Survival.scoring(), ScoringMode::AllGrade);
        assert_eq!(
            LinearPreset::Blitz.scoring(),
            ScoringMode::SpeedBonus(SpeedBonus {
                base: 500,
                max_bonus: 500,
                curve: SpeedBonusCurve::Linear,
            })
        );
    }

    #[test]
    fn mode_name_is_linear_for_all_v1_presets() {
        assert_eq!(LinearPreset::Classic.mode_name(), "linear");
        assert_eq!(LinearPreset::Blitz.mode_name(), "linear");
        assert_eq!(LinearPreset::Survival.mode_name(), "linear");
    }

    #[test]
    fn from_name_round_trips() {
        for p in [
            LinearPreset::Classic,
            LinearPreset::Blitz,
            LinearPreset::Survival,
        ] {
            assert_eq!(LinearPreset::from_name(p.mode_name()), None); // generic, not unique
            let snake = match p {
                LinearPreset::Classic => "classic",
                LinearPreset::Blitz => "blitz",
                LinearPreset::Survival => "survival",
            };
            assert_eq!(LinearPreset::from_name(snake), Some(p));
        }
        assert_eq!(LinearPreset::from_name("unknown"), None);
    }
}