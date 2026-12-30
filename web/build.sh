#!/usr/bin/env bash
# Builds the browser version of the game into `dist/`.
set -euo pipefail
cd "$(dirname "$0")/.."

target=wasm32-unknown-unknown
cargo build --profile wasm --target "$target"
rm -rf dist
mkdir dist
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section \
  --out-dir dist "target/$target/wasm/claboom.wasm"
cp web/index.html web/thumb.jpg dist/
du -h dist/*
