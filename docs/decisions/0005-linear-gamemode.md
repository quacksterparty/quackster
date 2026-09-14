# Linear gamemode + variants: classic, blitz, survival; millionaire deferred

The data layer already declares `Linear` mode with `LinearSource::{Questions, Pack, Filter}` (`api/src/data/types/game.rs`), but the runtime is a `todo!()` stub in `ModeState::Linear` (`api/src/game/state.rs`). This ADR resolves the linear runtime design and the variant surface — classic / blitz / survival / millionaire — before any code lands. See `docs/data-model.md` §Linear for the data shape.

## One mode, three v1 presets, millionaire deferred

Linear is **one mode** with `LinearRules` for linear-specific knobs and a small set of **Rust-defined presets** (`LinearPreset::{Classic, Blitz, Survival}`) that compose the same axes into recognizable gameplay. The classic / blitz / survival variants collapse into a single `LinearState` runtime; the `ModeState` enum does not gain a sibling.

The **millionaire** variant is deferred to v2. Its distinguishing mechanics — single floored player chosen by the moderator, escalating value ladder, eliminate-on-first-wrong — require a new `player_scope: single_selected` axis that no v1 preset needs. Adding it now bloats `LinearRules` for a future use case. The v2 ADR adds `player_scope` and the millionaire preset together. A "Millionaire Sample Pack" still ships in v1 — hand-curated `LinearSource::Questions` with the canonical 10-rung ladder (100/200/500/1k/2k/5k/10k/50k/250k/1M) authored as question data, ready for the v2 preset to consume.

## LinearRules: lives + advance policy

`LinearRules` (mirroring `GridQuizRules`) carries only what v1 needs:

```rust
pub struct LinearRules {
    pub lives: Lives,
    pub advance_policy: AdvancePolicy,
}

pub enum Lives { Infinite, Count(u8) }

pub enum AdvancePolicy { AllSubmitted, Timer, Manual }
```

- `lives` — how many wrong answers a player can give before elimination. `Infinite` for classic and blitz; `Count(3)` for survival. Reaching zero eliminates the player, or ends the session when only one remains.
- `advance_policy` — when the question phase ends. `AllSubmitted` (advance when every player has submitted or the timer fires) is the default for v1 presets — a missing submit must not stall the room. `Timer` is timer-only; `Manual` is reserved for a future host-controlled preset. No v1 preset uses `Manual`.

No global `value_ladder` field. Value assignment lives on the `LinearSource`.

## Scoring: one shared axis, extended

`ScoringMode` (shared across grid_quiz and linear) gains `SpeedBonus(SpeedBonus) { base, max_bonus, curve }`. The variant bundles an AllGrade-style award with a time multiplier — it is the "every correct answerer scores, fastest gets more" shape. `Blitz` enables it; classic and survival stay on `AllGrade`.

```rust
pub enum ScoringMode {
    FirstCorrect,
    AllGrade,
    ClosestWins,
    SpeedBonus(SpeedBonus),  // NEW
}

pub struct SpeedBonus {
    pub base: u32,
    pub max_bonus: u32,
    pub curve: SpeedBonusCurve,  // Linear | Step
}
```

Speed-bonus is not linear-only — a grid_quiz preset could award extra points to the first buzzer using the same variant. The grid runtime gains the corresponding behavior when a future preset needs it; the data type is ready now.

## Value source: per-question for `Questions`; ladder on `Pack` / `Filter`

Linear needs a per-question point value (the analog of grid_quiz's cell value). Where it lives depends on the source:

- `LinearSource::Questions { items }` — every item carries an explicit `value: u32`. Author sets values when curating. Validator requires `value` on every item.
- `LinearSource::Pack { pack_id, value_ladder: Option<Vec<u32>> }` — the ladder applies positionally (first question gets `ladder[0]`, etc.); exhausted ladder reuses the last entry.
- `LinearSource::Filter { filter, value_ladder: Option<Vec<u32>> }` — same.

The ladder is positional and contained to the source — there is no global `LinearRules.value_ladder`. Authoring a "Millionaire Sample Pack" is hand-curated `LinearSource::Questions` with explicit values; the v2 preset reads them.

## Presets

`LinearPreset` is a Rust enum declared alongside the runtime (`api/src/game/presets.rs`). Three variants ship in v1:

- `Classic` — `AllGrade`, infinite lives, `AllSubmitted`. Sample at `data/games/presets/classic.yaml`.
- `Blitz` — `SpeedBonus { base: 500, max_bonus: 500, curve: Linear }`, infinite lives, `AllSubmitted`. Sample at `data/games/presets/blitz.yaml`.
- `Survival` — `AllGrade`, three lives, `AllSubmitted`. Sample at `data/games/presets/survival.yaml`.

UI exposes them as preset tiles (`ts-rs` exports `LinearPreset`). YAML authoring stays open — any author may hand-roll a `LinearGame` without a preset; manifest validation applies equally.

## Defer to v2

- **`player_scope: single_selected`** — required for the millionaire preset; no v1 preset uses it. Lands with the v2 ADR.
- **Penalty / roguelike / streak scoring** — would require new axes (`on_wrong: LosePoints { fraction }`, `on_wrong: AwardOthers { fraction }`, per-player streak counter). No v1 preset uses them. Each is listed below as an open question with the minimum shape each would need.
- **`Manual` advance policy in a preset** — the data axis exists; no preset uses it yet.
- **`LinearSource::Pack` / `LinearSource::Filter` in a preset** — the data layer supports them; no v1 preset uses them. Adds when a content need surfaces.

## Consequences

`ModeState::Linear` becomes a real runtime (no more `todo!()`). Three presets ship in v1 with sample data under `data/games/presets/`. The runtime extracts a `Gamemode` trait when a second mode has real behavior — grid_quiz is the first, linear classic is the second, so the trait lands with the linear runtime, not before (per `architecture.md` §Gamemode model). The v2 ADR adds `player_scope` and the millionaire preset together, plus any of the deferred axes the first content author reaches for.

## Open questions for v2

- **Penalty scoring** — would add `LinearRules.on_wrong: Zero | LosePoints { fraction: f32 }` (default `Zero`). Covers the "correct = +value, wrong = −value" preset. Single field, one validator rule (`fraction ∈ [0.0, 1.0]`).
- **Roguelike scoring** — would add `LinearRules.on_wrong_others: Zero | GainPoints { fraction: f32 }`. The "wrong = −value/2 to self, +value/2 to others" preset. Pairs with penalty in the same field group.
- **Streak bonus** — requires per-player streak counter on `LinearState` + a new scoring variant (e.g. `StreakBonus { base, streak_multiplier, reset_on_wrong }`). Larger surface than the other two; defer until a real content need surfaces.
- **Millionaire preset** — single-preset v2 ADR. Adds `player_scope: AllPlayers | SingleSelected`, the canonical ladder as a `LinearPreset::Millionaire` constant, and a `Command::SelectActivePlayer { player }` for the moderator.