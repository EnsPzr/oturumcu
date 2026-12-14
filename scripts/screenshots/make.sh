#!/bin/sh
# README ekran görüntülerini uydurma demo oturumlarından yeniden üretir.
# Gerekenler: python3, rsvg-convert (librsvg); pyte'yi geçici bir venv'e kurar.
#   sh scripts/screenshots/make.sh
set -eu
cd "$(dirname "$0")/../.."
cargo build --release
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
python3 -m venv "$tmp/venv" && "$tmp/venv/bin/pip" -q install pyte
for lang in en tr; do
  python3 scripts/screenshots/mkdemo.py "$tmp/demo-$lang" "$lang"
  HOME=/Users/demo CLAUDE_CONFIG_DIR="$tmp/demo-$lang" OTURUMCU_LANG="$lang" \
    "$tmp/venv/bin/python" scripts/screenshots/snap.py target/release/oturumcu "$tmp/$lang.svg" 132 34
done
rsvg-convert -z 2 "$tmp/en.svg" -o assets/screenshot.png
rsvg-convert -z 2 "$tmp/tr.svg" -o assets/screenshot-tr.png
echo "assets/screenshot.png, assets/screenshot-tr.png"
