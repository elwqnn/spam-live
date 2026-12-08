import { describe, expect, it } from 'vitest';
import type { Client } from '#ui';
import { dashboardData, deckData } from './data.js';

const down = { GET: () => Promise.reject(new TypeError('fetch failed')) } as unknown as Client;
const url = new URL('http://localhost/');
const me = { id: 1 } as Parameters<typeof dashboardData>[2];

describe('dashboardData', () => {
	it('gives an offline home when the API does not answer', async () => {
		const data = await dashboardData(down, url, me);
		expect(data).toMatchObject({ offline: true, cards: [], stats: [], matches: [], top: [] });
		expect(data.steam).toBeNull();
	});

	it('is online when the API answers', async () => {
		const up = { GET: () => Promise.resolve({ data: [] }) } as unknown as Client;
		expect((await dashboardData(up, url, null)).offline).toBe(false);
	});
});

describe('deckData', () => {
	it('rejects without a floating rejection when the API does not answer', async () => {
		await expect(deckData(down, 1)).rejects.toThrow('fetch failed');
	});
});
