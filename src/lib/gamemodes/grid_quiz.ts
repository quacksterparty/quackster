import BoardCanvas from '$lib/components/curate/BoardCanvas.svelte';
import { pool, countFilledCells } from '$lib/data/pool.svelte';
import type { CurateDraft, GridQuizBoard } from '$lib/wire';
import type { GamemodeDescriptor } from './types';

export interface GridQuizCell {
	categoryIdx: number;
	point: number;
}

function isGrid(draft: CurateDraft): draft is CurateDraft & { board: GridQuizBoard } {
	return draft.board.mode === 'grid_quiz';
}

/** Per-cat point count derived from the cat[0] keyset — same assumption used
 *  in `pool.gridQuizProgress`. Cats share points by construction (addGridPoint
 *  updates every cat atomically), so this matches reality. */
function pointsPerCat(board: GridQuizBoard): number {
	if (board.categories.length === 0) return 0;
	return Object.keys(board.categories[0]!.questions).length;
}

export const gridQuiz: GamemodeDescriptor<GridQuizCell> = {
	id: 'grid_quiz',
	title: 'Grid Quiz',
	description: 'Jeopardy-style NxM board of categories × point values.',
	BoardComponent: BoardCanvas,
	emptyBoard: () => ({ mode: 'grid_quiz', categories: [] }),
	computeProgress(draft) {
		if (!isGrid(draft)) return 0;
		const board = draft.board;
		const cats = board.categories.length;
		const ppc = pointsPerCat(board);
		const total = cats * ppc;
		let filled = 0;
		for (const c of board.categories) {
			filled += countFilledCells(c, ppc);
		}
		return total ? filled / total : 0;
	},
	attach(draftId, pos, questionId, variant) {
		pool.attachGridQuestion(draftId, pos.categoryIdx, pos.point, questionId, variant);
	},
	detach(draftId, pos) {
		pool.detachGridQuestion(draftId, pos.categoryIdx, pos.point);
	},
	statusLine(draft) {
		if (!isGrid(draft)) return '';
		const board = draft.board;
		const cats = board.categories.length;
		const ppc = pointsPerCat(board);
		const total = cats * ppc;
		let filled = 0;
		let filtered = 0;
		for (const c of board.categories) {
			filled += countFilledCells(c, ppc);
			if (c.pack_ref || c.filter) filtered++;
		}
		const filterPart = filtered > 0 ? ` · ${filtered} random` : '';
		return `${cats} categories · ${filled}/${total} cells${filterPart}`;
	},
	cellLabel(cell, draft) {
		if (!isGrid(draft) || !cell) return '';
		const cat = draft.board.categories[cell.categoryIdx]?.name ?? '—';
		return `${cell.point} pts · ${cat}`;
	},
	getCellRef(cell, draft) {
		if (!cell || !isGrid(draft)) return null;
		const slot = draft.board.categories[cell.categoryIdx]?.questions[cell.point] ?? null;
		return slot ?? null;
	}
};
