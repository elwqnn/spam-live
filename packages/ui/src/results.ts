import {
	CancelCircleIcon,
	CheckmarkCircle02Icon,
	MinusSignCircleIcon
} from '@hugeicons/core-free-icons';
import { m } from '$paraglide/messages.js';
import { getLocale } from '$paraglide/runtime.js';

export const RESULTS = {
	win: { label: m.result_win, icon: CheckmarkCircle02Icon, tone: 'text-up' },
	loss: { label: m.result_loss, icon: CancelCircleIcon, tone: 'text-down' },
	draw: { label: m.result_draw, icon: MinusSignCircleIcon, tone: 'text-muted-foreground' }
};

export const minutes = (ms: number) =>
	new Intl.NumberFormat(getLocale(), {
		style: 'unit',
		unit: 'minute',
		unitDisplay: 'short'
	}).format(Math.max(1, Math.round(ms / 60_000)));
