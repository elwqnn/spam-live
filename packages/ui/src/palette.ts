export type Palette = 'brand' | 'win' | 'loss' | readonly string[];
export type Ink = readonly [token: string, tone: number];
export type Rgb = readonly [number, number, number];

export const INKS = ['plum', 'terra', 'straw', 'slate', 'moss'];
const BRAND: readonly Ink[] = INKS.map((token) => [token, 0]);
const WIN: readonly Ink[] = [
	['up', -0.6],
	['up', -0.1],
	['up', 0.55],
	['moss', -0.1],
	['up', -0.3]
];
const LOSS: readonly Ink[] = [
	['down', -0.6],
	['down', -0.15],
	['down', 0.4],
	['plum', 0.1],
	['down', -0.4]
];
const DEPTH = ['shadow', 'water', 'fire', 'nature', 'earth', 'divine', 'light'];

export function inks(palette: Palette): readonly Ink[] {
	if (palette === 'win') return WIN;
	if (palette === 'loss') return LOSS;
	const known = palette === 'brand' ? [] : palette.filter((name) => DEPTH.includes(name));
	if (!known.length) return BRAND;
	const [a, b, c, d] = Array.from({ length: 4 }, (_, i) => known[i % known.length]).sort(
		(x, y) => DEPTH.indexOf(x) - DEPTH.indexOf(y)
	);
	const single = a === d;
	return [
		[`el-${a}`, -0.5],
		[`el-${b}`, single ? -0.1 : 0],
		[`el-${d}`, single ? 0.45 : 0.2],
		[`el-${c}`, single ? -0.3 : 0],
		[`el-${d}`, single ? 0 : -0.1]
	];
}

export function rgb(hex: string): Rgb {
	const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.trim().slice(i, i + 2), 16) / 255);
	return [r, g, b];
}

export function colors(palette: Palette, read: (token: string) => Rgb): Rgb[] {
	return inks(palette).map(([token, tone]) => {
		const from = read(token);
		if (!tone) return from;
		const to = read(tone < 0 ? 'background' : 'primary');
		const mix = (i: number) => from[i] + (to[i] - from[i]) * Math.abs(tone);
		const [r, g, b] = [mix(0), mix(1), mix(2)];
		if (tone > 0) return [r, g, b];
		const gray = (r + g + b) / 3;
		const deep = (value: number) => Math.max(0, gray + (value - gray) * (1 - tone * 0.8));
		return [deep(r), deep(g), deep(b)];
	});
}
