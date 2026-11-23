import { client } from '#lib/host.js';
import { drafts } from '@spam-live/ui/workspace.js';
import { getLocale, type Locale } from '#lib/paraglide/runtime.js';
import type { Card, Client } from '@spam-live/ui';
import { namesData } from '@spam-live/ui/views/data.js';
import type { LayoutLoad } from './$types';

export const ssr = false;

const cardCache = new Map<Locale, Card[]>();

function cardList(api: Client, lang: Locale): Promise<Card[]> {
	const hit = cardCache.get(lang);
	if (hit) return Promise.resolve(hit);
	return api.GET('/api/cards', { params: { query: { lang } } }).then(
		(r) => {
			if (r.data) cardCache.set(lang, r.data);
			return r.data ?? [];
		},
		() => []
	);
}

export const load: LayoutLoad = async ({ depends }) => {
	depends('app:decks');
	const api = client();
	const names = namesData(api);
	const allCards = cardList(api, getLocale());
	const { me, meFailed } = await api.GET('/api/me').then(
		({ data, response }) => ({ me: data ?? null, meFailed: !data && response.status !== 401 }),
		() => ({ me: null, meFailed: true })
	);
	const mine = me
		? api.GET('/api/decks', { params: { query: { author: 'me', limit: 100 } } }).then(
				(r) => drafts(r.data ?? []),
				() => []
			)
		: [];
	return {
		me,
		meFailed,
		names: await names,
		allCards: await allCards,
		drafts: await mine
	};
};
