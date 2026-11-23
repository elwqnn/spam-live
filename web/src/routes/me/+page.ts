import { redirect } from '@sveltejs/kit';
import { href } from '#lib';
import type { PageLoad } from './$types';

export const load: PageLoad = ({ url }) => {
	redirect(308, href('/settings') + url.search);
};
