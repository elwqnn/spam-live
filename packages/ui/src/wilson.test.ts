import { describe, expect, it } from 'vitest';
import { percentRange } from './index';
import { wilson } from './wilson';

describe('wilson', () => {
	it('gives the win_score of the API as low', () => {
		const points: [number, number, number][] = [
			[6, 10, 0.3126695474501864],
			[1, 1, 0.20654329147389291],
			[50, 100, 0.40382982859014716],
			[12, 20, 0.38657794231520604],
			[0, 3, 0]
		];
		for (const [wins, games, low] of points) expect(wilson(wins, games)?.low).toBeCloseTo(low, 12);
	});

	it('gives a high bound that mirrors the low bound', () => {
		expect(wilson(4, 10)?.high).toBeCloseTo(1 - 0.3126695474501864, 12);
		expect(wilson(3, 3)?.high).toBe(1);
	});

	it('gives null at 0 games', () => {
		expect(wilson(0, 0)).toBeNull();
	});
});

describe('percentRange', () => {
	it('shows 2 bounds', () => {
		expect(percentRange({ low: 0.312, high: 0.687 })).toBe('31% – 69%');
	});

	it('shows 1 value without a sign when both bounds round to the same percent', () => {
		expect(percentRange({ low: 0.5, high: 0.502 })).toBe('50%');
	});
});
