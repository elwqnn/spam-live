import { api } from '#lib';
import { meData } from '@spam-live/ui/views/data.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, url, parent, depends }) => {
	depends('app:decks');
	const { me } = await parent();
	return { account: me ? await meData(api(fetch, url.origin), url, me) : null };
};
