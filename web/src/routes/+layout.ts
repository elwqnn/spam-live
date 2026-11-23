import { api } from '#lib';
import { namesData } from '@spam-live/ui/views/data.js';
import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ fetch, url, untrack }) => {
	const client = api(
		fetch,
		untrack(() => url.origin)
	);
	const [me, names] = await Promise.all([
		client.GET('/api/me').then(
			(r) => r.data ?? null,
			() => null
		),
		namesData(client)
	]);
	const devices = me
		? await client.GET('/api/me/devices').then(
				(r) => r.data ?? [],
				() => []
			)
		: [];
	return { me, names, devices };
};
