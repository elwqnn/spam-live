import { m } from '$paraglide/messages.js';
import { getLocale, locales } from '$paraglide/runtime.js';

export const STAR_BRACKETS = [0, 15, 30, 45, 60, 75, 90];
export const RANK_TOPS = [100, 500, 1000];

export const minStars = (param: string | null) => STAR_BRACKETS.find((b) => String(b) === param);
export const maxRank = (param: string | null) => RANK_TOPS.find((t) => String(t) === param);

const STARS_PER_GAME = Object.fromEntries(
	locales.map((locale) => [
		locale,
		new Intl.NumberFormat(locale, {
			minimumFractionDigits: 2,
			maximumFractionDigits: 2,
			signDisplay: 'exceptZero'
		})
	])
);

export const starsPerGame = (value: number | null | undefined) =>
	value == null ? '—' : STARS_PER_GAME[getLocale()].format(value);

export const starLabel = (stars: number, ranks: { threshold: number; name: string }[] = []) => {
	const rank = ranks.find((r) => r.threshold === stars)?.name;
	return rank ? m.stars_rank({ rank }) : m.stars_min({ stars });
};
