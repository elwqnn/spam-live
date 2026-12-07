import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Schemas } from '#ui';
import {
	closeTab,
	drafts,
	move,
	pinList,
	pushTab,
	read,
	refreshPin,
	tabList,
	tabOf,
	tabPath,
	togglePin,
	write,
	type Pin,
	type Tab
} from './workspace.js';

const pin = (id: number, name = `Deck ${id}`): Pin => ({
	id,
	name,
	cards: ['a', 'b', 'c', 'd'],
	winRate: 0.5,
	games: 10
});
const tab = (id: string, kind: Tab['kind'] = 'deck'): Tab => ({ kind, id, name: id });

describe('pins', () => {
	it('toggles a pin and keeps the order', () => {
		const one = togglePin([], pin(1));
		expect(one.map((p) => p.id)).toEqual([1]);
		const two = togglePin(one, pin(2));
		expect(two.map((p) => p.id)).toEqual([1, 2]);
		expect(togglePin(two, pin(1)).map((p) => p.id)).toEqual([2]);
	});

	it('refreshes only a pinned deck that changed', () => {
		const pins = [pin(1), pin(2)];
		expect(refreshPin(pins, pin(3))).toBe(pins);
		expect(refreshPin(pins, pin(2))).toBe(pins);
		const next = refreshPin(pins, pin(2, 'New name'));
		expect(next.map((p) => p.name)).toEqual(['Deck 1', 'New name']);
		expect(pins[1].name).toBe('Deck 2');
	});
});

describe('move', () => {
	it('moves an item to a new index', () => {
		expect(move([1, 2, 3, 4], 0, 2)).toEqual([2, 3, 1, 4]);
		expect(move([1, 2, 3, 4], 3, 0)).toEqual([4, 1, 2, 3]);
		expect(move([1, 2, 3], 1, 2)).toEqual([1, 3, 2]);
	});

	it('keeps the list for a move out of range', () => {
		const list = [1, 2, 3];
		expect(move(list, 1, 1)).toBe(list);
		expect(move(list, 0, -1)).toBe(list);
		expect(move(list, 2, 3)).toBe(list);
		expect(move(list, -1, 0)).toBe(list);
	});
});

describe('recent tabs', () => {
	it('puts the newest first with no duplicates and a max of 5', () => {
		let tabs: Tab[] = [];
		for (const id of ['1', '2', '3', '4', '5', '6']) tabs = pushTab(tabs, tab(id));
		expect(tabs.map((t) => t.id)).toEqual(['6', '5', '4', '3', '2']);
		tabs = pushTab(tabs, tab('3'));
		expect(tabs.map((t) => t.id)).toEqual(['3', '6', '5', '4', '2']);
	});

	it('keeps cards and decks with the same id apart', () => {
		const tabs = pushTab([tab('7', 'deck')], tab('7', 'card'));
		expect(tabs.map((t) => t.kind)).toEqual(['card', 'deck']);
	});

	it('keeps the list when the first tab does not change', () => {
		const tabs = [tab('1'), tab('2')];
		expect(pushTab(tabs, tab('1'))).toBe(tabs);
		expect(pushTab(tabs, { ...tab('1'), name: 'Other' })[0].name).toBe('Other');
	});

	it('closes a tab', () => {
		expect(closeTab([tab('1'), tab('1', 'card')], tab('1')).map((t) => t.kind)).toEqual(['card']);
	});
});

describe('drafts', () => {
	it('keeps the drafts, newest change first', () => {
		const deck = (id: number, status: 'draft' | 'public', updatedAt: string) =>
			({ id, status, updatedAt }) as Schemas['DeckItem'];
		const list = drafts([
			deck(1, 'draft', '2026-01-01T00:00:00Z'),
			deck(2, 'public', '2026-03-01T00:00:00Z'),
			deck(3, 'draft', '2026-02-01T00:00:00.5Z')
		]);
		expect(list.map((d) => d.id)).toEqual([3, 1]);
	});
});

describe('storage', () => {
	afterEach(() => vi.unstubAllGlobals());

	const store = (items: Record<string, string>) => ({
		getItem: (key: string) => items[key] ?? null,
		setItem: (key: string, value: string) => {
			items[key] = value;
		}
	});

	it('reads saved values and drops bad items', () => {
		vi.stubGlobal(
			'localStorage',
			store({
				pins: JSON.stringify([pin(1), { id: 'x' }, null]),
				recent: JSON.stringify([tab('1'), tab('2', 'card'), { kind: 'user' }])
			})
		);
		expect(read('pins', pinList, []).map((p) => p.id)).toEqual([1]);
		expect(read('recent', tabList, []).map((t) => t.id)).toEqual(['1', '2']);
	});

	it('drops repeated pins and tabs', () => {
		vi.stubGlobal(
			'localStorage',
			store({
				pins: JSON.stringify([pin(1), pin(2), pin(1, 'Again')]),
				recent: JSON.stringify([tab('1'), tab('1', 'card'), tab('1'), tab('2')])
			})
		);
		expect(read('pins', pinList, []).map((p) => p.name)).toEqual(['Deck 1', 'Deck 2']);
		expect(read('recent', tabList, []).map((t) => `${t.kind}:${t.id}`)).toEqual([
			'deck:1',
			'card:1',
			'deck:2'
		]);
	});

	it('gives the fallback for a missing, broken or wrong value', () => {
		vi.stubGlobal('localStorage', store({ broken: '{', object: '{"a":1}' }));
		expect(read('missing', pinList, [pin(9)])[0].id).toBe(9);
		expect(read('broken', pinList, [])).toEqual([]);
		expect(read('object', tabList, [])).toEqual([]);
	});

	it('gives the fallback when the storage fails', () => {
		vi.stubGlobal('localStorage', {
			getItem: () => {
				throw new Error('denied');
			},
			setItem: () => {
				throw new Error('denied');
			}
		});
		expect(read('pins', pinList, [])).toEqual([]);
		expect(() => write('pins', [])).not.toThrow();
	});

	it('writes JSON', () => {
		const items: Record<string, string> = {};
		vi.stubGlobal('localStorage', store(items));
		write('pins', [pin(2)]);
		expect(read('pins', pinList, [])).toEqual([pin(2)]);
	});
});

describe('tabOf', () => {
	const deck = { id: 7, name: 'Nightfall', cards: ['a', 'b'] };
	const card = { id: 'c', name: null };

	it('makes the tab of the kind', () => {
		expect(tabOf('deck', { deck, card })).toEqual({
			kind: 'deck',
			id: '7',
			name: 'Nightfall',
			card: 'a'
		});
		expect(tabOf('card', { deck, card })).toEqual({ kind: 'card', id: 'c', name: 'c' });
	});

	it('gives nothing without the kind or its data', () => {
		expect(tabOf(null, { deck })).toBeNull();
		expect(tabOf('card', { deck })).toBeNull();
	});

	it('has the path of its page', () => {
		expect(tabPath({ kind: 'deck', id: '7', name: '' })).toBe('/decks/7');
		expect(tabPath({ kind: 'card', id: 'c', name: '' })).toBe('/cards/c');
	});
});
