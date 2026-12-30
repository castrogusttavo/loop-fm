#!/usr/bin/env bash
set -euo pipefail
dist=${1:?usage: playlist.sh <dist-dir>}
for json in "$dist"/*.json; do
  [[ $(basename "$json") == station.json ]] && continue
  hash=$(cat "$json" "${json%.json}.ogg" | sha256sum | cut -c1-12)
  jq -c --arg hash "$hash" '{slug, title, artist, length_ms, hash: $hash}' "$json"
done | jq -s . > "$dist/station.json.part"
mv "$dist/station.json.part" "$dist/station.json"
