import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = ({ cookies }) => ({
	sidebar: cookies.get('sidebar') !== 'closed'
});
