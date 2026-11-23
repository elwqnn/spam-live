import { api } from '#lib';
import { drafts } from '@spam-live/ui/workspace.js';
import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ fetch, url, parent, untrack, depends, data }) => {
	depends('app:decks');
	const { me } = await parent();
	const mine = me
		? await api(
				fetch,
				untrack(() => url.origin)
			)
				.GET('/api/decks', { params: { query: { author: 'me', limit: 100 } } })
				.then(
					(r) => drafts(r.data ?? []),
					() => []
				)
		: [];
	return { ...data, drafts: mine };
};
