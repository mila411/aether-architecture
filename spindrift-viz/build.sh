#!/bin/sh
# Builds the unmodified solver plus the thin export layer for wasm32 and
# places the module beside the page. Needs: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")"
cargo build --release --locked --offline --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/spindrift_viz.wasm web/spindrift_viz.wasm
ls -l web/spindrift_viz.wasm
