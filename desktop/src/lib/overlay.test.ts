import { describe, expect, it } from 'vitest';
import { shown, type OverlayState } from './overlay.js';

const card = { id: 'a', name: 'A', element: 'fire', image: 'x', stats: null };

const state = (patch: Partial<OverlayState>): OverlayState => ({
	phase: 'hidden',
	interactive: false,
	dismissed: false,
	lang: 'en',
	blocks: { deck: true, session: true, recap: true, shop: false, draft: false },
	deck: [card, card, card, card],
	recap: null,
	session: { wins: 0, losses: 0, net: 0, stars: null },
	...patch
});

describe('overlay blocks', () => {
	it('follows the phase in the game window', () => {
		expect(shown(state({}), false)).toEqual([]);
		expect(shown(state({ phase: 'launched' }), false)).toEqual(['deck', 'session']);
		expect(shown(state({ phase: 'draft' }), false)).toEqual(['draft', 'session']);
		expect(shown(state({ phase: 'shop', deck: null }), false)).toEqual(['shop', 'session']);
		expect(shown(state({ phase: 'recap' }), false)).toEqual(['recap', 'session']);
		expect(shown(state({ phase: 'shop', dismissed: true }), false)).toEqual([]);
		expect(shown(state({ phase: 'shop', interactive: true }), false)).toEqual([]);
	});

	it('filters the blocks for OBS', () => {
		const all = { deck: true, session: true, recap: true, shop: true, draft: true };
		expect(shown(state({}), true)).toEqual(['deck', 'session']);
		expect(shown(state({ phase: 'shop' }), true)).toEqual(['deck', 'session']);
		expect(shown(state({ phase: 'shop', blocks: all }), true)).toEqual(['deck', 'shop', 'session']);
		expect(shown(state({ phase: 'draft', blocks: all, deck: null }), true)).toEqual(['session']);
		expect(shown(state({ phase: 'recap', dismissed: true, interactive: true }), true)).toEqual([
			'deck',
			'recap',
			'session'
		]);
		expect(
			shown(state({ phase: 'recap', blocks: { ...all, recap: false, session: false } }), true)
		).toEqual(['deck']);
	});
});
