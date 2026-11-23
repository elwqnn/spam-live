import { createContext } from 'svelte';
import { fail } from '@sveltejs/kit';
import type { SubmitFunction } from '$app/forms';
import { page } from '$app/state';
import type { Schemas } from '@spam-live/ui';
import { closeDialog } from '@spam-live/ui/writes.js';
import { cookieMaxAge, cookieName, localizeHref, type Locale } from './paraglide/runtime.js';

export * from '@spam-live/ui';
export { apiBase, art, client, home, href, loginHref, queryHref, writes } from './host.js';

export const saveLanguage = (locale: Locale) => {
	document.cookie = `${cookieName}=${locale}; path=/; max-age=${cookieMaxAge}; SameSite=Lax`;
};

export const languageHref = (locale: Locale) =>
	localizeHref(page.url.pathname + page.url.search, { locale });

export const changeLanguage = (locale: Locale) => {
	saveLanguage(locale);
	location.assign(languageHref(locale));
};

export type Root = {
	feedback: () => void;
	readonly presence: Schemas['Online'] | undefined;
	readonly status: { live: boolean; label: string; href: string } | undefined;
};

export const [root, setRoot] = createContext<Root>();

export const formAction = (url: { search: string }, name: string) =>
	`?/${name}${url.search.replace('?', '&')}`;

export function result(key: string, res: { error?: unknown; response: Response }) {
	if (res.response.ok) return { key, error: null };
	const body = res.error as { error?: string } | undefined;
	return fail(res.response.status, { key, error: body?.error ?? res.response.statusText });
}

export const closeAfter: SubmitFunction =
	({ submitter }) =>
	async ({ result, update, formElement }) => {
		closeDialog(submitter ?? formElement);
		if (result.type === 'success') formElement.closest('details')?.removeAttribute('open');
		await update();
	};
