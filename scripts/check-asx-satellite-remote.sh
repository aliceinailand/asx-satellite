#!/usr/bin/env bash
# Assert this working tree has a distinct GitHub remote for ASX Satellite.
set -euo pipefail
cd "$(dirname "$0")/.."
remotes="$(git remote -v)"
echo "$remotes"
echo "$remotes" | grep -E 'aliceinailand/asx-satellite(\.git)?\b' >/dev/null
# Must not be the only remote if copper-asx origin is expected; Satellite URL must differ from copper-asx.
sat_urls="$(echo "$remotes" | awk '/asx-satellite/ {print $2}' | sort -u)"
cop_urls="$(echo "$remotes" | awk '/copper-asx/ {print $2}' | sort -u)"
test -n "$sat_urls"
# Satellite lines must not contain copper-asx
echo "$remotes" | awk '/asx-satellite/ && /copper-asx/ { exit 1 }'
# If copper-asx is present, URLs must differ
if test -n "$cop_urls"; then
  test "$sat_urls" != "$cop_urls"
fi
# Live remote HEAD must resolve
head="$(git ls-remote "$(echo "$sat_urls" | head -1)" HEAD | awk '{print $1}')"
test -n "$head"
test "${#head}" -eq 40
echo "OK asx-satellite remote=$sat_urls HEAD=$head"
