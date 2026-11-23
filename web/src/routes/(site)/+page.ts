import { api } from '#lib';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { PageLoad } from './$types';

const settled = <T>(request: Promise<{ data?: T }>) =>
	request.then(
		(r) => r.data ?? null,
		() => null
	);

export const load: PageLoad = async ({ fetch, url, untrack, data }) => {
	const client = api(
		fetch,
		untrack(() => url.origin)
	);
	const lang = getLocale();
	const [cards, decks, tox, news, players] = await Promise.all([
		settled(client.GET('/api/cards', { params: { query: { lang } } })),
		settled(client.GET('/api/stats/decks', { params: { query: { sort: 'stars', limit: 3 } } })),
		settled(client.GET('/api/stats/tox', { params: { query: { lang } } })),
		settled(client.GET('/api/steam/news')),
		settled(client.GET('/api/steam/players'))
	]);
	return {
		...data,
		cards: cards ?? [],
		decks: decks?.slice(0, 3) ?? [],
		tox: tox?.tox.slice(0, 3) ?? [],
		patch: news?.[0] ?? null,
		players: players?.current ?? null
	};
};
