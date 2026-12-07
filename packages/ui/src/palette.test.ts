import { describe, expect, it } from 'vitest';
import { colors, inks, rgb } from './palette';

const tokens = (palette: Parameters<typeof inks>[0]) => inks(palette).map(([token]) => token);
const brand = ['plum', 'terra', 'straw', 'slate', 'moss'];

const HEX: Record<string, string> = {
	background: '#000000',
	primary: '#ffffff',
	plum: '#543b78',
	terra: '#e36140',
	straw: '#edc966',
	slate: '#4585b3',
	moss: '#6b9e5e',
	'el-fire': '#ff0000'
};
const read = (token: string) => rgb(HEX[token]);

describe('inks', () => {
	it('gives the 5 brand inks', () => {
		expect(inks('brand')).toEqual(brand.map((token) => [token, 0]));
	});

	it('falls back to brand with no known element', () => {
		expect(tokens([])).toEqual(brand);
		expect(tokens(['void', ''])).toEqual(brand);
	});

	it('uses each element of a deck, the darkest as the base and the lightest as the highlight', () => {
		const deck = inks(['nature', 'shadow', 'fire', 'light']);
		expect(deck.map(([token]) => token)).toEqual([
			'el-shadow',
			'el-fire',
			'el-light',
			'el-nature',
			'el-light'
		]);
		expect(deck[0][1]).toBeLessThan(0);
	});

	it('does not depend on the order of the cards', () => {
		expect(inks(['light', 'fire', 'shadow', 'nature'])).toEqual(
			inks(['nature', 'shadow', 'fire', 'light'])
		);
	});

	it('repeats the elements of a deck with fewer than 4', () => {
		expect(new Set(tokens(['water', 'fire']))).toEqual(new Set(['el-water', 'el-fire']));
		expect(new Set(tokens(['water', 'fire', 'earth']))).toEqual(
			new Set(['el-water', 'el-fire', 'el-earth'])
		);
	});

	it('drops the unknown elements of a deck', () => {
		expect(inks(['fire', 'void'])).toEqual(inks(['fire']));
	});

	it('makes 5 tones of 1 element for a card', () => {
		expect(new Set(tokens(['fire']))).toEqual(new Set(['el-fire']));
		expect(new Set(inks(['fire']).map(([, tone]) => tone)).size).toBeGreaterThanOrEqual(4);
	});

	it('uses the result tokens for a win and a loss', () => {
		expect(tokens('win')).toContain('up');
		expect(tokens('loss')).toContain('down');
	});
});

describe('colors', () => {
	it('reads the tokens as rgb from 0 to 1', () => {
		expect(colors('brand', read)).toHaveLength(5);
		expect(colors('brand', read)[1]).toEqual([227 / 255, 97 / 255, 64 / 255]);
	});

	it('mixes a tone below 0 to the background and above 0 to the primary', () => {
		const [deep, body, high] = colors(['fire'], read);
		expect(deep[0]).toBeLessThan(body[0]);
		expect(deep[1]).toBe(0);
		expect(high[1]).toBeGreaterThan(0);
	});
});
