#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
image=loop-fm-studio
mkdir -p dist
if (($# == 0)); then set -- songs/*.rb; fi

for json in dist/*.json; do
  slug=$(basename "$json" .json)
  [[ $slug == '*' || $slug == station || -f songs/$slug.rb ]] || rm -f "dist/$slug".{json,ogg,key}
done

built=
for song in "$@"; do
  slug=$(basename "$song" .rb)
  key=$(cat "songs/$slug.rb" studio/{Dockerfile,init.rb,render.rb} | sha256sum | cut -d' ' -f1)
  if [[ -f dist/$slug.ogg && $(cat "dist/$slug.key" 2>/dev/null) == "$key" ]]; then
    echo "$slug: unchanged"
    continue
  fi
  [[ $built ]] || docker build -q -t "$image" studio >/dev/null
  built=1
  for attempt in 1 2 3; do
    status=0
    docker run --rm --network none --memory 2g --pids-limit 256 --cpu-shares 8192 \
      -v "$PWD/songs:/songs:ro" -v "$PWD/dist:/dist" \
      "$image" "/songs/$slug.rb" /dist || status=$?
    ((status == 75 && attempt < 3)) || break
    echo "$slug: trying again" >&2
  done
  ((status == 0)) || exit "$status"
  echo "$key" > "dist/$slug.key"
done
studio/playlist.sh dist
