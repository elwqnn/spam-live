import type { Snippet } from 'svelte';
import { MediaQuery } from 'svelte/reactivity';
import { goto, preloadData } from '$app/navigation';
import { page } from '$app/state';
import { modalKind, type Modal } from './modal.js';
import type { Schemas } from './index.js';
import { tabOf, type Tab } from './workspace.js';
import { closeRecent, visit } from './workspace.svelte.js';

export type Layout = 'sheet' | 'editor';

const wide = new MediaQuery('min-width: 64rem', true);
const roomy = new MediaQuery('min-width: 80rem', true);
const tall = new MediaQuery('min-height: 45rem', true);

const mode = $state({ ready: false, advanced: false });
let save: (on: boolean) => void = () => undefined;

class Bench {
	picked = $state.raw<Modal | null>(null);
	match = $state<string | null>(null);
	last = $state.raw<Schemas['MyMatch'] | null>(null);
	tray = $state.raw<Snippet | null>(null);
	tool = $state.raw<{ title: string; body: Snippet } | null>(null);
	paths = $state.raw<string[]>([]);
	side = $state<boolean | null>(null);
	low = $state<boolean | null>(null);
	left = $state(208);
	split = $state(552);
	height = $state(196);
	drag = $state(false);
	online = $state<number>();

	get open() {
		return !!this.tool || (this.side ?? (!mode.ready || roomy.current));
	}

	get up() {
		return !!this.tray && (this.low ?? (!mode.ready || tall.current));
	}
}

export const bench = new Bench();

export function setup(advanced: boolean, keep: (on: boolean) => void) {
	mode.advanced = advanced;
	save = keep;
}

export const ready = () => (mode.ready = true);

export const advanced = () => mode.advanced;

export function setAdvanced(on: boolean) {
	mode.advanced = on;
	save(on);
}

export const docked = () => !!page.route.id?.startsWith('/(app)') && (!mode.ready || wide.current);

export const layout = (): Layout => (mode.advanced && docked() ? 'editor' : 'sheet');

let clicks = 0;

export function drop() {
	clicks++;
	bench.picked = null;
	bench.match = null;
}

async function load(href: string) {
	const url = new URL(href, location.href);
	const kind = modalKind(url.pathname);
	const result = kind && (await preloadData(url.href).catch(() => null));
	if (!kind || !result || result.type === 'redirect') return null;
	if (result.type !== 'loaded' || result.status !== 200) return result.status;
	return { kind, href: url.href, data: result.data } satisfies Modal;
}

const opened = (found: Awaited<ReturnType<typeof load>>) =>
	typeof found === 'object' && found ? found : null;

export async function suggest(href: string, tab?: Tab) {
	const id = ++clicks;
	const found = await load(href);
	if (id !== clicks) return;
	const modal = opened(found);
	if (modal) bench.picked = modal;
	else if (tab && found === 404) closeRecent(tab);
}

export async function pick(href: string, tab?: Tab) {
	const id = ++clicks;
	const found = await load(href);
	if (id !== clicks) return;
	const modal = opened(found);
	if (modal) {
		bench.picked = modal;
		bench.match = null;
		bench.side = true;
		const { deck } = modal.data as { deck?: Schemas['DeckDetail'] };
		const now = tabOf(modal.kind, modal.data);
		if (now) visit(now, modal.kind === 'deck' ? deck : undefined);
	} else if (!tab) goto(href);
	else if (found === 404) closeRecent(tab);
}

export async function refresh() {
	const current = bench.picked;
	if (!current) return;
	const found = await load(current.href);
	if (bench.picked !== current) return;
	const modal = opened(found);
	if (modal) bench.picked = modal;
	if (found !== 404) return;
	bench.picked = null;
	const tab = tabOf(current.kind, current.data);
	if (tab) closeRecent(tab);
}
