import { flushSync } from 'svelte';
import type { Attachment } from 'svelte/attachments';

const waiting = new WeakMap<Element, () => void>();
const watchers = new Map<string, IntersectionObserver>();
const queue: (() => void)[] = [];
let pumping = false;

function watcher(margin: string) {
	let watch = watchers.get(margin);
	if (watch) return watch;
	watch = new IntersectionObserver(
		(entries, self) => {
			const above: [Element, number][] = [];
			for (const { isIntersecting, target, boundingClientRect: box } of entries) {
				if (!isIntersecting) continue;
				waiting.get(target)?.();
				waiting.delete(target);
				self.unobserve(target);
				if (box.bottom <= 0) above.push([target, box.height]);
			}
			if (!above.length) return;
			const y = scrollY;
			flushSync();
			const delta = above.reduce(
				(sum, [node, h]) => sum + node.getBoundingClientRect().height - h,
				0
			);
			const rest = delta - (scrollY - y);
			if (rest) scrollBy({ top: rest, behavior: 'instant' });
		},
		{ rootMargin: margin }
	);
	watchers.set(margin, watch);
	return watch;
}

export const near =
	(show: () => void, margin = '100% 0px'): Attachment<HTMLElement> =>
	(node) => {
		const watch = watcher(margin);
		waiting.set(node, show);
		watch.observe(node);
		return () => {
			waiting.delete(node);
			watch.unobserve(node);
		};
	};

function pump() {
	if (pumping) return;
	pumping = true;
	requestAnimationFrame(() =>
		setTimeout(() => {
			pumping = false;
			queue.shift()?.();
			if (queue.length) pump();
		})
	);
}

export const soon =
	(show: () => void, margin?: string): Attachment<HTMLElement> =>
	(node) => {
		queue.push(show);
		pump();
		const stop = near(show, margin)(node);
		return () => {
			const index = queue.indexOf(show);
			if (index >= 0) queue.splice(index, 1);
			stop?.();
		};
	};
