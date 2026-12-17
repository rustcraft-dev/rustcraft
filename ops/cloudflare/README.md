# Cloudflare

The zone `rustcraft.dev` is on Cloudflare (Free plan), which is also its registrar. Nothing
here is applied by a script: this page is the reference to compare the dashboard with, and to
update along with any change made there.

## Records

| Name | Type | Value | Proxy |
|---|---|---|---|
| `rustcraft.dev` | A, AAAA | the machine's addresses | proxied |
| `wiki` | A, AAAA | the machine's addresses | proxied |
| `account`, `status`, `dev`, `admin` | CNAME | `rustcraft.dev` | proxied |
| `hub`, `test` | CNAME | `rustcraft.dev` | DNS only |
| `play` | A, AAAA | the machine's addresses | DNS only |
| `dl` | CNAME | `rustcraft.dev` | proxied |
| `www` | AAAA | `100::` | proxied, redirected (below) |
| `rustcraft.dev` | MX | `0 .` | |
| `rustcraft.dev` | TXT | `v=spf1 -all` | |
| `_dmarc` | TXT | `v=DMARC1; p=reject; adkim=s; aspf=s` | |
| `*._domainkey` | TXT | `v=DKIM1; p=` | |
| `rustcraft.dev` | CAA | `0 issue "letsencrypt.org"`, `0 issue "sectigo.com"` | |

- `play` cannot be proxied: the game servers speak UDP. `hub` is not, nor `test` (the test server: its hub and its worlds, `apps/hub/README.md`, "The test server"), nor the web admin it
  serves at `hub.rustcraft.dev/admin/`: the hub limits sign-ups and logins per client address,
  which a proxy would replace with its own (`apps/hub/README.md`, step 1).
- `dl` is the Forge (`ops/caddy/README.md`): proxied so that Cloudflare, not the machine,
  sends the downloads of the launchers and the players again and again; the cache rule below
  keeps them.
- `wiki`, `account`, `status`, `dev` and `admin` are old names kept for their redirects only
  (since 2026-12-13): Caddy sends them, path kept, to `rustcraft.dev/wiki/` (`wiki` and
  `dev`), `rustcraft.dev/account/`, `rustcraft.dev/status/` and `hub.rustcraft.dev` (`ops/caddy/rustcraft.caddy`). Nothing is logged in on
  them any more, so `admin` is proxied like the others.
- The domain sends and receives no mail: a null MX, an SPF and a DMARC that refuse everything,
  and an empty DKIM key. Replace them if an address `@rustcraft.dev` is ever wanted (Email
  Routing sets its own MX and SPF; keep the DMARC).
- CAA allows the authorities of Caddy (Let's Encrypt, and ZeroSSL, which is Sectigo, as its
  fallback). Cloudflare adds those of its own edge certificates by itself.
- DNSSEC is on; the registrar being Cloudflare, it publishes the DS record itself.

## Settings

| Setting | Value | Why |
|---|---|---|
| SSL/TLS mode | Full (strict) | Caddy holds a valid certificate for every name |
| Minimum TLS version | 1.2 | |
| Always Use HTTPS | off | Caddy redirects HTTP itself, and renews its certificates through port 80 |
| HSTS | off | sent by Caddy (`ops/caddy/rustcraft.caddy`), one source |
| Browser Cache TTL | Respect Existing Headers | Caddy sets `Cache-Control` per file |
| Email Obfuscation, Server Side Excludes, Automatic HTTPS Rewrites | off | the pages leave Caddy unchanged |
| Rocket Loader, Polish, minification | off | the builds already optimise the sites |
| Smart Tiered Cache | on | |

## Rules

- Single Redirect: `www.rustcraft.dev` to `https://rustcraft.dev`, 301, path and query kept.
- Cache Rule "Forge blobs": on `dl.rustcraft.dev` under `/v1/blobs/`, eligible for cache
  whatever the extension, kept a year at the edge (the files are named by their SHA-256 and never
  change), the query string left out of the key. The rest, the manifests among them, is not
  kept at the edge (`cf-cache-status: DYNAMIC`, Cloudflare caches no `.json` by default), so a new
  manifest needs no purge. Tested on 2026-12-14: a blob is `MISS`, then `HIT`.
- No other rule: no config, transform or firewall rule. Caddy holds the redirects of the
  sites (`ops/caddy/rustcraft.caddy`).
