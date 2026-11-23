import { afterEach, describe, expect, it, vi } from 'vitest';

type Fake = { callback: IntersectionObserverCallback; observed: Set<Element> };
const observers: Fake[] = [];

vi.stubGlobal(
	'IntersectionObserver',
	class {
		observed = new Set<Element>();
		constructor(public callback: IntersectionObserverCallback) {
			observers.push(this as unknown as Fake);
		}
		observe(node: Element) {
			this.observed.add(node);
		}
		unobserve(node: Element) {
			this.observed.delete(node);
		}
	}
);
const scrollBy = vi.fn();
vi.stubGlobal('scrollBy', scrollBy);
vi.stubGlobal('scrollY', 0);

const { near, soon } = await import('./near');

const node = (height: number) =>
	({ getBoundingClientRect: () => ({ height }) }) as unknown as HTMLElement;
const entry = (target: Element, top: number, height: number, isIntersecting = true) =>
	({ target, isIntersecting, boundingClientRect: { top, bottom: top + height, height } }) as never;

afterEach(() => scrollBy.mockClear());

describe('near', () => {
	it('shows a node once it comes near and stops watching it', () => {
		const show = vi.fn();
		const a = node(100);
		near(show, 'test-show')(a);
		const [watch] = observers.slice(-1);
		watch.callback([entry(a, 2000, 100, false)], watch as never);
		expect(show).not.toHaveBeenCalled();
		watch.callback([entry(a, 500, 100)], watch as never);
		expect(show).toHaveBeenCalledOnce();
		expect(watch.observed.has(a)).toBe(false);
		expect(scrollBy).not.toHaveBeenCalled();
	});

	it('keeps the view still when nodes above the viewport grow', () => {
		const above = node(180);
		const across = node(300);
		const below = node(250);
		for (const n of [above, across, below]) near(() => {}, 'test-scroll')(n);
		const [watch] = observers.slice(-1);
		watch.callback(
			[entry(above, -200, 100), entry(across, -50, 100), entry(below, 400, 100)],
			watch as never
		);
		expect(scrollBy).toHaveBeenCalledWith({ top: 80, behavior: 'instant' });
	});

	it('scrolls only by the part that browser scroll anchoring did not apply', () => {
		const grown = (height: number, anchored: number) =>
			({
				getBoundingClientRect: () => {
					vi.stubGlobal('scrollY', anchored);
					return { height };
				}
			}) as unknown as HTMLElement;
		for (const [anchored, rest] of [
			[80, 0],
			[50, 30]
		]) {
			vi.stubGlobal('scrollY', 0);
			scrollBy.mockClear();
			const a = grown(180, anchored);
			near(() => {}, 'test-anchor')(a);
			const [watch] = observers.slice(-1);
			watch.callback([entry(a, -200, 100)], watch as never);
			if (rest) expect(scrollBy).toHaveBeenCalledWith({ top: rest, behavior: 'instant' });
			else expect(scrollBy).not.toHaveBeenCalled();
		}
	});

	it('mounts one queued node per task, in order, and skips a node that unmounts', () => {
		vi.useFakeTimers();
		vi.stubGlobal('requestAnimationFrame', (fn: () => void) => setTimeout(fn, 16));
		const shown: string[] = [];
		const [a, b, c] = ['a', 'b', 'c'].map((id) => soon(() => shown.push(id))(node(100)));
		(b as () => void)();
		vi.advanceTimersToNextTimer().advanceTimersToNextTimer();
		expect(shown).toEqual(['a']);
		vi.runAllTimers();
		expect(shown).toEqual(['a', 'c']);
		for (const stop of [a, c]) (stop as () => void)();
		vi.useRealTimers();
	});
});
