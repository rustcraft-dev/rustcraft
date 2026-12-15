import { app } from '@rustcraft/web-config/vite.js';

// The shared configuration of the apps of apps/web (apps/web/README.md)
export default app({
	kit: {
		// Served at rustcraft.dev/account/ (ops/caddy/rustcraft.caddy): every link, file and
		// fetch of its own goes through $app/paths
		paths: { base: '/account' }
	}
});
