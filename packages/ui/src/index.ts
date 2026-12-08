import { error } from '@sveltejs/kit';
import createClient from 'openapi-fetch';
import { m } from '$paraglide/messages.js';
import { getLocale, locales } from '$paraglide/runtime.js';
import type { components, paths } from './api.js';

export type Schemas = components['schemas'];
export type Card = Schemas['CardSummary'];
export type CardDetail = Schemas['CardDetail'];
export type CardMap = Map<string, Card>;
export type Client = ReturnType<typeof api>;

export const OFFLINE = 503;

export const api = (fetch: typeof globalThis.fetch, baseUrl: string) =>
	createClient<paths>({
		baseUrl,
		fetch: (request: Request, init?: RequestInit) =>
			fetch(request, init).catch((e) => {
				if (request.signal.aborted) throw e;
				return new Response(null, { status: OFFLINE, statusText: 'Offline' });
			})
	});

export function ok<T>(res: { data?: T; response: Response }): T {
	if (res.response.ok && res.data !== undefined) return res.data;
	const status = res.response.status;
	if (status === 400 || status === 404) error(404, 'Not Found');
	if (status >= 502 && status <= 504) error(OFFLINE, 'Offline');
	error(502, 'API error');
}

export const percent = (value: number | null | undefined) =>
	value == null
		? '—'
		: new Intl.NumberFormat(getLocale(), { style: 'percent', maximumFractionDigits: 1 }).format(
				value
			);

export function percentRange({ low, high }: { low: number; high: number }) {
	const format = new Intl.NumberFormat(getLocale(), { style: 'percent', maximumFractionDigits: 0 });
	const text = format.format(low);
	return text === format.format(high) ? text : format.formatRange(low, high);
}

const SIGNED = Object.fromEntries(
	locales.map((locale) => [
		locale,
		new Intl.NumberFormat(locale, {
			minimumFractionDigits: 1,
			maximumFractionDigits: 1,
			signDisplay: 'exceptZero'
		})
	])
);

export const signed = (value: number) => SIGNED[getLocale()].format(value);

export const points = (change: number) => m.points({ value: signed(change * 100) });

export const entryName = (entry: { id: string; name?: string | null }) => entry.name ?? entry.id;

export const STEAM_STORE = 'https://store.steampowered.com/app/2902720/';

export const modeName = (mode: number) => (mode === 10 ? m.mode_ranked() : m.mode_n({ n: mode }));

export const formatDate = (iso: string) =>
	new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeZone: 'UTC' }).format(
		new Date(iso)
	);

export { fold, glossaryAnchor } from './description.js';
export { formatChange, movers, winRateColor } from './change.js';
export { cn } from 'cn';

export type WithoutChild<T> = T extends { child?: unknown } ? Omit<T, 'child'> : T;
export type WithoutChildren<T> = T extends { children?: unknown } ? Omit<T, 'children'> : T;
export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;
export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & { ref?: U | null };
