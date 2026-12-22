#!/usr/bin/env bash
# Tells the search engines of IndexNow (Bing, Yandex, Seznam, Naver...) which pages of rustcraft.dev
# to read again, after a deploy of the site or of the wiki: every address of the sitemaps, or the
# addresses given. Its key is the file `<key>.txt` of apps/web/site/static, served at the root of
# rustcraft.dev, which proves the site is ours. Google does not read IndexNow: it reads the
# sitemap (robots.txt names it).
#
#   tools/dev/indexnow.sh                    every page of the site and of the wiki
#   tools/dev/indexnow.sh --wiki             the wiki's only (/wiki/sitemap.xml)
#   tools/dev/indexnow.sh URL...             those addresses
#   tools/dev/indexnow.sh --dry-run [...]    prints what it would send, sends nothing
#
# Run it once the new pages are live: the engines fetch them when told.
set -euo pipefail

HOST=rustcraft.dev
API=https://api.indexnow.org/indexnow
root=$(cd "$(dirname "$0")/../.." && pwd)

key_file=$(find "$root/apps/web/site/static" -maxdepth 1 -regextype posix-extended -regex '.*/[0-9a-f]{32}\.txt' | head -n 1)
[ -n "$key_file" ] || { echo "indexnow: no <key>.txt in apps/web/site/static" >&2; exit 1; }
key=$(basename "$key_file" .txt)

dry=0
sitemaps=("https://$HOST/sitemap.xml" "https://$HOST/wiki/sitemap.xml")
urls=()
for arg in "$@"; do
	case "$arg" in
		--dry-run) dry=1 ;;
		--wiki) sitemaps=("https://$HOST/wiki/sitemap.xml") ;;
		-h|--help) sed -n '2,13p' "$0"; exit 0 ;;
		https://$HOST/*) urls+=("$arg") ;;
		*) echo "indexnow: $arg is not an address of $HOST" >&2; exit 1 ;;
	esac
done

# The served key must be the one here, or the engines refuse every address
served=$(curl -fsS "https://$HOST/$key.txt" || true)
if [ "$served" != "$key" ]; then
	echo "indexnow: https://$HOST/$key.txt does not serve the key: deploy the site first" >&2
	[ "$dry" = 1 ] || exit 1
fi

# The <loc> of a sitemap, and of the sitemaps an index names
locs() { curl -fsS "$1" | grep -o '<loc>[^<]*</loc>' | sed -e 's/<loc>//' -e 's/<\/loc>//' -e 's/&amp;/\&/g'; }
if [ ${#urls[@]} -eq 0 ]; then
	while read -r loc; do
		case "$loc" in
			*.xml) while read -r page; do urls+=("$page"); done < <(locs "$loc") ;;
			*) urls+=("$loc") ;;
		esac
	done < <(for sitemap in "${sitemaps[@]}"; do locs "$sitemap"; done)
fi
[ ${#urls[@]} -gt 0 ] || { echo "indexnow: no address to send" >&2; exit 1; }

# At most 10 000 addresses a request
total=${#urls[@]}
for ((at = 0; at < total; at += 10000)); do
	body=$(printf '%s\n' "${urls[@]:at:10000}" | python3 -c '
import json, sys
host, key = sys.argv[1], sys.argv[2]
urls = [line.strip() for line in sys.stdin if line.strip()]
print(json.dumps({"host": host, "key": key, "keyLocation": f"https://{host}/{key}.txt", "urlList": urls}))
' "$HOST" "$key")
	count=$(( total - at < 10000 ? total - at : 10000 ))
	if [ "$dry" = 1 ]; then
		echo "would send $count addresses to $API:"
		printf '%s\n' "${urls[@]:at:10000}" | head -n 5
		[ "$count" -gt 5 ] && echo "..."
		continue
	fi
	status=$(printf '%s' "$body" | curl -sS -o /dev/stderr -w '%{http_code}' \
		-H 'Content-Type: application/json; charset=utf-8' --data-binary @- "$API")
	# 200: received; 202: received, the key still being checked
	case "$status" in
		200|202) echo "indexnow: $count addresses sent ($status)" ;;
		*) echo "indexnow: the API answered $status" >&2; exit 1 ;;
	esac
done
