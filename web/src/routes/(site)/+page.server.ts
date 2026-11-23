import { api } from '#lib';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ fetch, url }) => {
	const release = await api(fetch, url.origin)
		.GET('/api/desktop/release')
		.then(
			(r) => r.data ?? null,
			() => null
		);
	return { release };
};
