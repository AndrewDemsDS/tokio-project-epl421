#!/usr/bin/env bash
# Build the submission zip: epl421-g5-tokio.zip with the deck, all sources, scripts and results.
# Usage: scripts/package.sh
set -euo pipefail
cd "$(dirname "$0")/.."

name="epl421-g5-tokio"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

mkdir "$tmp/$name"
cp -r Cargo.toml Cargo.lock README.md PROTOCOL.md \
    examples baseline loadtest chat-server scripts "$tmp/$name/"
mkdir -p "$tmp/$name/slides" "$tmp/$name/docs"
cp slides/epl421-g5-tokio.pptx "$tmp/$name/slides/"
cp -r docs/results "$tmp/$name/docs/"

rm -f "$name.zip"
(cd "$tmp" && python3 -m zipfile -c "$name.zip" "$name")
mv "$tmp/$name.zip" .
echo "created $name.zip"
