import { describe, expect, it } from 'vitest';
import { ago } from './ago';

const now = Date.parse('2026-11-24T12:00:00Z');

describe('ago', () => {
	it('uses the largest full unit', () => {
		expect(ago('2026-11-24T11:48:00Z', now, 'en')).toBe('12 min. ago');
		expect(ago('2026-11-24T10:01:00Z', now, 'en')).toBe('1 hr. ago');
		expect(ago('2026-11-21T11:00:00Z', now, 'en')).toBe('3 days ago');
		expect(ago('2026-11-24T11:48:00Z', now, 'fr')).toBe('il y a 12\u00a0min');
	});

	it('gives this minute for now and for a later time', () => {
		expect(ago('2026-11-24T11:59:30Z', now, 'en')).toBe('this minute');
		expect(ago('2026-11-24T12:05:00Z', now, 'en')).toBe('this minute');
	});

	it('gives nothing after 30 days or for a bad date', () => {
		expect(ago('2026-10-01T12:00:00Z', now, 'en')).toBeNull();
		expect(ago('nothing', now, 'en')).toBeNull();
	});
});
