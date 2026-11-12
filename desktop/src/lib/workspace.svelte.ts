import { untrack } from 'svelte';
import type { Schemas } from '@spam-live/ui';
import {
	closeTab,
	move,
	nameList,
	pinList,
	pushTab,
	read,
	refreshPin,
	snapshot,
	tabList,
	togglePin,
	write,
	type Pin,
	type Tab
} from './workspace.js';

type Deck = Schemas['DeckDetail'];

export const workspace = $state({
	pins: read<Pin[]>('pins', pinList, []),
	tabs: read<Tab[]>('recent', tabList, []),
	closed: read<string[]>('sections', nameList, [])
});

function setPins(pins: Pin[]) {
	if (pins === workspace.pins) return;
	workspace.pins = pins;
	write('pins', pins);
}

function setTabs(tabs: Tab[]) {
	if (tabs === workspace.tabs) return;
	workspace.tabs = tabs;
	write('recent', tabs);
}

export const isPinned = (id: number) => workspace.pins.some((p) => p.id === id);

export const togglePinned = (deck: Deck) => setPins(togglePin(workspace.pins, snapshot(deck)));

export const unpin = (id: number) => setPins(workspace.pins.filter((p) => p.id !== id));

export const movePin = (from: number, to: number) => setPins(move(workspace.pins, from, to));

export const closeRecent = (tab: Tab) => setTabs(closeTab(workspace.tabs, tab));

export function toggleSection(name: string) {
	const closed = workspace.closed.includes(name)
		? workspace.closed.filter((n) => n !== name)
		: [...workspace.closed, name];
	workspace.closed = closed;
	write('sections', closed);
}

export function visit(tab: Tab, deck?: Deck) {
	untrack(() => {
		setTabs(pushTab(workspace.tabs, tab));
		if (deck) setPins(refreshPin(workspace.pins, snapshot(deck)));
	});
}
