import { app } from '@rustcraft/web-config/vite.js';

// (read from the environment of the dev server; the app's types know nothing of Node's)
const hub = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env
	.VITE_ADMIN_HUB;

// The shared configuration of the apps of apps/web (apps/web/README.md)
export default app({
	// One page for every route: the hub serves index.html for any path under /admin/ that has no
	// file, and the app routes in the browser.
	fallback: 'index.html',
	kit: {
		// The hub serves the build under /admin/. Paths stay absolute, since the same index.html
		// answers /admin/accounts/<id> as well as /admin/.
		paths: { base: '/admin', relative: false },

		// The meta of the page; the hub sends the same policy as a header, with frame-ancestors,
		// which a meta cannot carry. Its 'sha256-…' hashes are of the inline bootstrap script,
		// added by SvelteKit here and computed by the hub for the header.
		csp: {
			mode: 'hash',
			directives: {
				'default-src': ['self'],
				'script-src': ['self'],
				'style-src': ['self', 'unsafe-inline'],
				'img-src': ['self', 'data:'],
				'connect-src': ['self'],
				'base-uri': ['none'],
				'form-action': ['self'],
				'object-src': ['none']
			}
		}
	},
	build: {
		// Fonts and images stay files: the policy has no data: for fonts.
		assetsInlineLimit: 0
	},
	// `VITE_ADMIN_HUB=http://127.0.0.1:8080 bun run dev:admin`: the dev server sends the API to
	// that hub, and the pages read it instead of the fixtures (client.ts). The hub refuses a
	// request of another origin than its own, which the proxy names. The shared `server` is
	// replaced, so its `fs` is said again.
	...(hub
		? {
				server: {
					fs: { allow: ['..'] },
					proxy: {
						'/v1': { target: hub, changeOrigin: true, headers: { origin: new URL(hub).origin } }
					}
				}
			}
		: {})
});
