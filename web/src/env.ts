import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	API_URL: {
		description: 'Base URL of the API for server-side requests',
		schema: (value) => (value || 'http://localhost:18080').replace(/\/$/, '')
	}
});
