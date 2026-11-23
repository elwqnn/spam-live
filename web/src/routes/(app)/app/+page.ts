import { api } from '#lib';
import { dashboardData } from '@spam-live/ui/views/data.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, url, parent, depends }) => {
	depends('app:decks');
	const { me } = await parent();
	return dashboardData(api(fetch, url.origin), url, me);
};
