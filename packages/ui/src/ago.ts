import { createSubscriber } from 'svelte/reactivity';
import type { Locale } from '$paraglide/runtime.js';

const UNITS = [
	['day', 86_400],
	['hour', 3600],
	['minute', 60]
] as const;
const DAYS = 30;

const tick = createSubscriber((update) => {
	const timer = setInterval(update, 60_000);
	return () => clearInterval(timer);
});

export function now() {
	tick();
	return Date.now();
}

export function ago(iso: string, now: number, locale: Locale) {
	const seconds = Math.max(0, (now - Date.parse(iso)) / 1000);
	const [unit, size] = UNITS.find(([, size]) => seconds >= size) ?? UNITS[2];
	const count = Math.floor(seconds / size);
	if (!Number.isFinite(seconds) || (unit === 'day' && count > DAYS)) return null;
	return new Intl.RelativeTimeFormat(locale, { style: 'short', numeric: 'auto' }).format(
		-count,
		unit
	);
}
