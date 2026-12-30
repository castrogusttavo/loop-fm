#!/bin/sh
set -eu

repo=castrogusttavo/loop-fm
dir=${LOOP_FM_DIR:-$HOME/.local/bin}

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) target=x86_64-linux ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-linux ;;
  Darwin-arm64) target=aarch64-macos ;;
  Darwin-x86_64) target=x86_64-macos ;;
  *) echo "loop-fm: no build for $(uname -s) $(uname -m) yet. Try: cargo install --git https://github.com/$repo" >&2; exit 1 ;;
esac

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
file=loop-fm-$target.tar.gz
url=https://github.com/$repo/releases/latest/download
curl -fsSL "$url/$file" -o "$tmp/$file"
curl -fsSL "$url/$file.sha256" -o "$tmp/$file.sha256"
if command -v sha256sum >/dev/null; then sum=sha256sum; else sum="shasum -a 256"; fi
(cd "$tmp" && $sum -c "$file.sha256" >/dev/null) || { echo "loop-fm: checksum mismatch, nothing installed" >&2; exit 1; }

tar -xzf "$tmp/$file" -C "$tmp"
mkdir -p "$dir"
install -m 755 "$tmp/loop-fm" "$dir/loop-fm"
echo "loop-fm installed in $dir"
case ":$PATH:" in
  *":$dir:"*) echo "Run: loop-fm" ;;
  *) echo "Add $dir to your PATH, then run: loop-fm" ;;
esac
