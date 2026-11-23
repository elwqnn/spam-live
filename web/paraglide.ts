import type { CompilerOptions } from '@inlang/paraglide-js';

export const paraglide = {
	project: '../packages/ui/project.inlang',
	outdir: './src/lib/paraglide',
	emitTsDeclarations: true,
	strategy: ['cookie', 'preferredLanguage', 'url', 'baseLocale'],
	routeStrategies: [{ match: '/fr/:path(.*)?', strategy: ['url', 'baseLocale'] }]
} satisfies CompilerOptions;
