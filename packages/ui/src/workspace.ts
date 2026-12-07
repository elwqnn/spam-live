import type { Schemas } from '#ui';

export type Pin = {
	id: number;
	name: string;
	cards: string[];
	winRate: number | null;
	games: number;
};
export type Tab = { kind: 'card' | 'deck'; id: string; name: string; card?: string };

export const RECENT_MAX = 5;

const record = (value: unknown): value is Record<string, unknown> =>
	typeof value === 'object' && value !== null;

const strings = (value: unknown): value is string[] =>
	Array.isArray(value) && value.every((v) => typeof v === 'string');

const isPin = (v: unknown): v is Pin =>
	record(v) &&
	Number.isInteger(v.id) &&
	typeof v.name === 'string' &&
	strings(v.cards) &&
	(v.winRate === null || typeof v.winRate === 'number') &&
	typeof v.games === 'number';

const isTab = (v: unknown): v is Tab =>
	record(v) &&
	(v.kind === 'card' || v.kind === 'deck') &&
	typeof v.id === 'string' &&
	typeof v.name === 'string' &&
	(v.card === undefined || typeof v.card === 'string');

function unique<T>(list: T[], key: (item: T) => string) {
	const seen = new Set<string>();
	return list.filter((item) => {
		const k = key(item);
		if (seen.has(k)) return false;
		seen.add(k);
		return true;
	});
}

export const tabKey = (tab: Tab) => `${tab.kind}:${tab.id}`;

export const tabPath = (tab: Tab) => `/${tab.kind}s/${tab.id}`;

export function tabOf(kind: Tab['kind'] | null | undefined, data: object): Tab | null {
	const { deck, card } = data as { deck?: Schemas['Deck']; card?: Schemas['CardBase'] };
	if (kind === 'deck' && deck)
		return { kind, id: String(deck.id), name: deck.name, card: deck.cards[0] };
	if (kind === 'card' && card) return { kind, id: card.id, name: card.name ?? card.id };
	return null;
}

export const pinList = (value: unknown) =>
	Array.isArray(value) ? unique(value.filter(isPin), (p) => String(p.id)) : null;

export const tabList = (value: unknown) =>
	Array.isArray(value) ? unique(value.filter(isTab), tabKey).slice(0, RECENT_MAX) : null;

export const nameList = (value: unknown) => (strings(value) ? value : null);

export function read<T>(key: string, parse: (value: unknown) => T | null, fallback: T): T {
	try {
		const raw = localStorage.getItem(key);
		return raw === null ? fallback : (parse(JSON.parse(raw)) ?? fallback);
	} catch {
		return fallback;
	}
}

export function write(key: string, value: unknown) {
	try {
		localStorage.setItem(key, JSON.stringify(value));
	} catch {
		return;
	}
}

export const snapshot = (deck: Schemas['DeckDetail']): Pin => ({
	id: deck.id,
	name: deck.name,
	cards: [...deck.cards],
	winRate: deck.stats.current.winRate ?? null,
	games: deck.stats.current.games
});

export const togglePin = (pins: Pin[], pin: Pin) =>
	pins.some((p) => p.id === pin.id) ? pins.filter((p) => p.id !== pin.id) : [...pins, pin];

const samePin = (a: Pin, b: Pin) => JSON.stringify(a) === JSON.stringify(b);

export function refreshPin(pins: Pin[], pin: Pin) {
	const at = pins.findIndex((p) => p.id === pin.id);
	if (at < 0 || samePin(pins[at], pin)) return pins;
	return pins.map((p, i) => (i === at ? pin : p));
}

export function move<T>(list: T[], from: number, to: number) {
	if (from === to || from < 0 || to < 0 || from >= list.length || to >= list.length) return list;
	const out = [...list];
	out.splice(to, 0, ...out.splice(from, 1));
	return out;
}

const sameTab = (a: Tab, b: Tab) => a.kind === b.kind && a.id === b.id;

export function pushTab(tabs: Tab[], tab: Tab) {
	const first = tabs[0];
	if (first && sameTab(first, tab) && first.name === tab.name && first.card === tab.card)
		return tabs;
	return [tab, ...tabs.filter((t) => !sameTab(t, tab))].slice(0, RECENT_MAX);
}

export const closeTab = (tabs: Tab[], tab: Tab) => tabs.filter((t) => !sameTab(t, tab));

export const drafts = (decks: Schemas['DeckItem'][]) =>
	decks
		.filter((d) => d.status === 'draft')
		.sort((a, b) => Date.parse(b.updatedAt) - Date.parse(a.updatedAt));
