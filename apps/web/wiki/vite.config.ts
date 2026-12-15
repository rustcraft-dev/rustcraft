import { app } from '@rustcraft/web-config/vite.js';

// The shared configuration of the apps of apps/web (apps/web/README.md)
export default app({
	kit: {
		// Served at rustcraft.dev/wiki/ (ops/caddy/rustcraft.caddy): every link, file and fetch
		// of its own goes through #lib/paths.ts. Absolute paths, so that the addresses written
		// into the data of a page hold on every page.
		paths: { base: '/wiki', relative: false }
	},
	// apps/web/ui, and the Markdown of the whole repository (#lib/server/docs.ts)
	server: { fs: { allow: ['../../..'] } }
});
