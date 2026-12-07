import { untrack } from 'svelte';
import { browser } from '$app/env';
import type { Schemas } from '#ui';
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

export const workspace = $state({ pins: [] as Pin[], tabs: [] as Tab[], closed: [] as string[] });

let restored = false;

export function restore() {
	if (restored || !browser) return;
	restored = true;
	workspace.pins = read('pins', pinList, []);
	workspace.tabs = read('recent', tabList, []);
	workspace.closed = read('sections', nameList, []);
}

export function forget() {
	workspace.pins = [];
	workspace.tabs = [];
	try {
		localStorage.removeItem('pins');
		localStorage.removeItem('recent');
	} catch {
		return;
	}
}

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

export function togglePinned(deck: Deck) {
	restore();
	setPins(togglePin(workspace.pins, snapshot(deck)));
}

export function unpin(id: number) {
	restore();
	setPins(workspace.pins.filter((p) => p.id !== id));
}

export function movePin(from: number, to: number) {
	restore();
	setPins(move(workspace.pins, from, to));
}

export function closeRecent(tab: Tab) {
	restore();
	setTabs(closeTab(workspace.tabs, tab));
}

export function toggleSection(name: string) {
	restore();
	const closed = workspace.closed.includes(name)
		? workspace.closed.filter((n) => n !== name)
		: [...workspace.closed, name];
	workspace.closed = closed;
	write('sections', closed);
}

export function visit(tab: Tab, deck?: Deck) {
	untrack(() => {
		restore();
		setTabs(pushTab(workspace.tabs, tab));
		if (deck) setPins(refreshPin(workspace.pins, snapshot(deck)));
	});
}
