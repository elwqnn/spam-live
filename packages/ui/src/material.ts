import { untrack } from 'svelte';
import type { Attachment } from 'svelte/attachments';
import { INKS, type Palette, type Rgb } from './palette.js';
import { FRAGMENTS, palette, program, token, type Kind } from './shader.js';

type Side = 'left' | 'top' | 'bottom';

export type Look = {
	kind: Kind;
	palette?: Palette;
	seed?: number;
	cell?: number;
	levels?: number;
	speed?: number;
	weight?: number;
	gray?: boolean;
	moire?: boolean;
	fixed?: boolean;
	flat?: Side;
	zone?: number;
	art?: string;
};

type Linked = { program: WebGLProgram; at: Map<string, WebGLUniformLocation | null> };
type Art = { texture: WebGLTexture | null; aspect: number; ready: Promise<void> };
type Clock = { time: number; since: number; burst: number };
type View = { width: number; height: number; ratio: number; unit: number; time: number };

type Shared = {
	gl: WebGLRenderingContext;
	programs: Map<Kind, Linked | null>;
	arts: Map<string, Art>;
	still: boolean;
	resize: ResizeObserver;
	view: IntersectionObserver;
	page: ResizeObserver;
};

const INTERVAL = 1000 / 20;
const BURST = 1200;
const PUSH = 14;
const WIDE = 960;
const ARTS = 16;
const SIDES: Record<Side, [number, number, number]> = {
	left: [1, 0, 0],
	bottom: [0, 1, 0],
	top: [0, -1, 0]
};

export const DEFAULTS: Partial<Record<Kind, { cell: number; levels: number }>> = {
	dither: { cell: 2, levels: 3 },
	contour: { cell: 32, levels: 48 },
	engrave: { cell: 6, levels: 2 },
	halftone: { cell: 5, levels: 2 },
	blueprint: { cell: 8, levels: 2 }
};

const shown: HTMLCanvasElement[] = [];
const moving: HTMLCanvasElement[] = [];
const clocks = new WeakMap<Element, Clock>();
const looks = new WeakMap<Element, Look>();
let origins = new WeakMap<Element, [number, number]>();
let shared: Shared | null = null;
let ink: Rgb | null = null;
let broken = false;
let frame = 0;
let last = 0;

const drop = (list: HTMLCanvasElement[], canvas: HTMLCanvasElement) => {
	const index = list.indexOf(canvas);
	if (index >= 0) list.splice(index, 1);
};

const clock = (canvas: Element) => clocks.get(canvas) ?? { time: 0, since: 0, burst: 0 };
const drift = ({ since }: Clock, now: number) => (since ? (now - since) / 1000 : 0);
const push = ({ burst }: Clock, now: number) =>
	burst ? PUSH * (1 - (1 - Math.min((now - burst) / BURST, 1)) ** 3) : 0;

const link = (s: Shared, kind: Kind) => {
	let linked = s.programs.get(kind);
	if (linked === undefined) {
		const made = program(s.gl, FRAGMENTS[kind]);
		linked = made && { program: made, at: new Map() };
		s.programs.set(kind, linked);
	}
	return linked;
};

const load = (s: Shared, url: string) => {
	const hit = s.arts.get(url);
	if (hit) return hit;
	const { gl } = s;
	const image = new Image();
	image.crossOrigin = 'anonymous';
	image.src = url;
	const art: Art = {
		texture: null,
		aspect: 1,
		ready: image.decode().then(() => {
			art.texture = gl.createTexture();
			art.aspect = image.naturalWidth / image.naturalHeight;
			gl.bindTexture(gl.TEXTURE_2D, art.texture);
			gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
			gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, image);
			gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
			gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
			gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
		})
	};
	s.arts.set(url, art);
	if (s.arts.size > ARTS) {
		const [[key, old]] = s.arts;
		gl.deleteTexture(old.texture);
		s.arts.delete(key);
	}
	return art;
};

const bare = (canvas: HTMLCanvasElement) => {
	canvas.dataset.bare = '';
	canvas.getContext('2d')?.clearRect(0, 0, canvas.width, canvas.height);
};

const paint = (
	s: Shared,
	canvas: HTMLCanvasElement,
	look: Look,
	view: View,
	[left, top]: [number, number] = [0, 0]
) => {
	const { gl } = s;
	const ctx = canvas.getContext('2d');
	const width = Math.round(view.width * view.ratio);
	const height = Math.round(view.height * view.ratio);
	if (!ctx || !width || !height) return;
	if (gl.isContextLost()) return bare(canvas);
	const art = look.art ? load(s, look.art) : null;
	if (art && !art.texture) return;
	const linked = link(s, look.kind);
	if (!linked) return bare(canvas);
	if (canvas.dataset.bare !== undefined) delete canvas.dataset.bare;
	const source = gl.canvas as HTMLCanvasElement;
	const w = Math.ceil(width / view.unit);
	const h = Math.ceil(height / view.unit);
	if (canvas.width !== width) canvas.width = width;
	if (canvas.height !== height) canvas.height = height;
	if (source.width < w) source.width = w;
	if (source.height < h) source.height = h;
	const at = (name: string) => {
		if (!linked.at.has(name)) linked.at.set(name, gl.getUniformLocation(linked.program, name));
		return linked.at.get(name) ?? null;
	};
	const ratio = view.ratio / view.unit;
	const { cell = 0, levels = 0, weight = 1 } = { ...DEFAULTS[look.kind], ...look };
	const seed = look.seed ?? 0;
	gl.useProgram(linked.program);
	gl.viewport(0, 0, w, h);
	gl.bindTexture(gl.TEXTURE_2D, art?.texture ?? null);
	palette(look.palette ?? 'brand').forEach((rgb, i) => gl.uniform3fv(at(INKS[i]), rgb));
	ink ??= token('primary');
	gl.uniform3fv(at('ink'), ink);
	gl.uniform2f(at('origin'), left, -(top + height / view.ratio));
	gl.uniform2f(at('size'), w / ratio, h / ratio);
	gl.uniform1f(at('ratio'), ratio);
	gl.uniform1f(at('time'), 20 + view.time * (look.speed ?? 1));
	gl.uniform1f(at('cell'), cell);
	gl.uniform1f(at('levels'), levels);
	gl.uniform1f(at('weight'), weight);
	gl.uniform1f(at('gray'), look.gray ? 1 : 0);
	gl.uniform1f(at('moire'), look.moire ? 1 : 0);
	gl.uniform1f(at('aspect'), art?.aspect ?? 0);
	gl.uniform2f(at('seed'), (seed * 7.31) % 97, (seed * 3.17) % 89);
	gl.uniform3fv(at('side'), look.flat ? SIDES[look.flat] : [0, 0, 1]);
	gl.uniform1f(at('zone'), look.zone ?? (look.flat === 'left' ? 0.26 : 0.1));
	gl.drawArrays(gl.TRIANGLES, 0, 3);
	ctx.imageSmoothingEnabled = look.kind !== 'dither';
	ctx.clearRect(0, 0, width, height);
	ctx.drawImage(source, 0, source.height - h, w, h, 0, 0, w * view.unit, h * view.unit);
};

const unit = (look: Look, ratio: number, half = false) => {
	const { cell = 0 } = { ...DEFAULTS.dither, ...look };
	if (look.kind === 'dither') return Math.max(1, Math.round(cell * ratio));
	return half ? 2 : 1;
};

const draw = (s: Shared, canvas: HTMLCanvasElement) => {
	const look = looks.get(canvas);
	if (!look) return;
	const now = performance.now();
	const state = clock(canvas);
	const view = {
		width: canvas.clientWidth,
		height: canvas.clientHeight,
		ratio: Math.min(devicePixelRatio, 2),
		unit: 1,
		time: state.time + drift(state, now) + push(state, now)
	};
	if (look.kind !== 'lines') {
		view.unit = unit(look, view.ratio, view.width > WIDE && moving.includes(canvas));
		paint(s, canvas, look, view);
		return;
	}
	let origin = origins.get(canvas);
	if (!origin) {
		const rect = canvas.getBoundingClientRect();
		origin = [rect.left + scrollX, rect.top + scrollY];
		origins.set(canvas, origin);
	}
	paint(s, canvas, look, view, origin);
};

const refresh = (s: Shared, canvas: HTMLCanvasElement) => {
	const url = looks.get(canvas)?.art;
	const art = url && !s.gl.isContextLost() ? load(s, url) : null;
	if (!art || art.texture) return draw(s, canvas);
	art.ready.then(
		() => draw(s, canvas),
		() => bare(canvas)
	);
};

const loop = (now: number) => {
	frame = 0;
	if (!shared || !moving.length) return;
	if (now - last >= INTERVAL) {
		last = now;
		for (const canvas of [...moving]) {
			const state = clock(canvas);
			if (state.burst && now - state.burst >= BURST) {
				clocks.set(canvas, { ...state, time: state.time + PUSH, burst: 0 });
				if (!state.since) drop(moving, canvas);
			}
			if (shown.includes(canvas)) draw(shared, canvas);
		}
	}
	frame = requestAnimationFrame(loop);
};

const start = (canvas: HTMLCanvasElement) => {
	if (!moving.includes(canvas)) moving.push(canvas);
	frame ||= requestAnimationFrame(loop);
};

const init = (): Shared | null => {
	const gl = document.createElement('canvas').getContext('webgl', { antialias: false });
	if (!gl?.getExtension('OES_standard_derivatives')) {
		gl?.getExtension('WEBGL_lose_context')?.loseContext();
		broken = true;
		return null;
	}
	const s: Shared = {
		gl,
		programs: new Map(),
		arts: new Map(),
		still: matchMedia('(prefers-reduced-motion: reduce)').matches,
		resize: new ResizeObserver((entries) => {
			for (const entry of entries) {
				origins.delete(entry.target);
				draw(s, entry.target as HTMLCanvasElement);
			}
		}),
		view: new IntersectionObserver((entries) => {
			for (const entry of entries) {
				const canvas = entry.target as HTMLCanvasElement;
				drop(shown, canvas);
				if (!entry.isIntersecting) continue;
				origins.delete(canvas);
				shown.push(canvas);
				refresh(s, canvas);
			}
		}),
		page: new ResizeObserver(() => {
			origins = new WeakMap();
			const ratio = Math.min(devicePixelRatio, 2);
			for (const canvas of shown) {
				const stale = canvas.width !== Math.round(canvas.clientWidth * ratio);
				if (stale || looks.get(canvas)?.kind === 'lines') draw(s, canvas);
			}
		})
	};
	s.page.observe(document.documentElement);
	gl.canvas.addEventListener('webglcontextlost', (e) => {
		e.preventDefault();
		s.programs.clear();
		s.arts.clear();
		shown.forEach(bare);
	});
	gl.canvas.addEventListener('webglcontextrestored', () => {
		gl.getExtension('OES_standard_derivatives');
		for (const canvas of shown) refresh(s, canvas);
	});
	return s;
};

const ready = () => {
	if (!shared && !broken) shared = init();
	return shared;
};

export function update(canvas: HTMLCanvasElement, look: Look) {
	looks.set(canvas, look);
	if (shared && shown.includes(canvas)) refresh(shared, canvas);
}

export const material =
	(get: () => Look): Attachment<HTMLCanvasElement> =>
	(canvas) => {
		const s = ready();
		if (!s || !canvas.getContext('2d')) {
			canvas.dataset.bare = '';
			return;
		}
		const look = untrack(get);
		looks.set(canvas, look);
		s.resize.observe(canvas);
		s.view.observe(canvas);

		const host = look.fixed ? null : canvas.parentElement;
		const held = new Set<'hover' | 'focus'>();
		const hold = (by: 'hover' | 'focus', on: boolean) => {
			if (s.still) return;
			if (on) held.add(by);
			else held.delete(by);
			const now = performance.now();
			const state = clock(canvas);
			const since = held.size ? now : 0;
			clocks.set(canvas, { ...state, time: state.time + drift(state, now), since });
			if (since) start(canvas);
			else if (!state.burst) {
				drop(moving, canvas);
				if (look.kind !== 'lines') draw(s, canvas);
			}
		};
		const enter = () => hold('hover', true);
		const leave = () => hold('hover', false);
		const focus = () => host?.matches(':focus-visible') && hold('focus', true);
		const blur = () => held.has('focus') && hold('focus', false);
		host?.addEventListener('pointerenter', enter);
		host?.addEventListener('pointerleave', leave);
		if (look.kind !== 'lines') {
			host?.addEventListener('focus', focus);
			host?.addEventListener('blur', blur);
		}

		return () => {
			host?.removeEventListener('pointerenter', enter);
			host?.removeEventListener('pointerleave', leave);
			host?.removeEventListener('focus', focus);
			host?.removeEventListener('blur', blur);
			const state = clock(canvas);
			const time = state.time + drift(state, performance.now());
			clocks.set(canvas, { time, since: 0, burst: 0 });
			drop(moving, canvas);
			drop(shown, canvas);
			origins.delete(canvas);
			s.resize.unobserve(canvas);
			s.view.unobserve(canvas);
		};
	};

export function burst(canvas: HTMLCanvasElement) {
	if (!shared || shared.still || !looks.has(canvas)) return;
	const now = performance.now();
	const state = clock(canvas);
	clocks.set(canvas, { ...state, time: state.time + push(state, now), burst: now });
	start(canvas);
}

export async function still(look: Look, width: number, height: number, ratio = 2) {
	const s = ready();
	if (!s) return null;
	if (look.art) await load(s, look.art).ready;
	const canvas = document.createElement('canvas');
	paint(s, canvas, look, { width, height, ratio, unit: unit(look, ratio), time: 0 });
	return canvas;
}
