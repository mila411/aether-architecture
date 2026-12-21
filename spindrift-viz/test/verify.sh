#!/bin/sh
# Verifies that native Rust, the archived CSV and the WebAssembly build agree.
# Run from anywhere:  spindrift-viz/test/verify.sh
# Needs stable Rust with the wasm32-unknown-unknown and wasm32-wasip1 targets,
# and Node.js 20 or newer. Nothing outside target/ directories and a
# temporary directory is written.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
viz="$(dirname "$here")"
repo="$(dirname "$viz")"
csv="$repo/docs/spindrift/witness.csv"
wasm="$viz/web/spindrift_viz.wasm"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
export NODE_NO_WARNINGS=1

echo "== build"
(cd "$repo" && cargo build -q --release --locked --offline -p aether-spindrift --example soundings)
(cd "$repo" && cargo build -q --release --locked --offline -p aether-spindrift --example soundings --target wasm32-wasip1)
(cd "$viz" && cargo build -q --release --locked --offline)
(cd "$viz" && cargo build -q --release --locked --offline --lib --target wasm32-unknown-unknown)
cmp "$viz/target/wasm32-unknown-unknown/release/spindrift_viz.wasm" "$wasm" \
  && echo "web/spindrift_viz.wasm is byte-identical to a fresh build of this source" \
  || echo "note: web/spindrift_viz.wasm differs from a fresh build here (other toolchain or path); the copy in web/ is the one tested below"

echo "== 1. unmodified trial, native: soundings witness vs docs/spindrift/witness.csv"
"$repo/target/release/examples/soundings" witness > "$out/native.csv"
cmp "$out/native.csv" "$csv"
echo "identical, $(wc -l < "$csv") lines, $(wc -c < "$csv") bytes"

echo "== 2. unmodified trial, WebAssembly (wasm32-wasip1): soundings witness vs docs/spindrift/witness.csv"
node "$here/wasi_run.mjs" "$repo/target/wasm32-wasip1/release/examples/soundings.wasm" witness > "$out/wasi.csv"
cmp "$out/wasi.csv" "$csv"
echo "identical, $(wc -l < "$out/wasi.csv") lines, $(wc -c < "$out/wasi.csv") bytes"

echo "== 3. the page's module vs the same code run natively, every frame, every word"
"$viz/target/release/native_trace" > "$out/native.trace"
node "$here/wasm_trace.mjs" "$wasm" > "$out/wasm.trace"
cmp "$out/native.trace" "$out/wasm.trace"
echo "identical, $(wc -l < "$out/wasm.trace") frames x $(head -1 "$out/wasm.trace" | wc -w) words"

echo "== 4. the page's module vs the archived weak rows, and the coincidence itself"
node "$here/check.mjs" "$wasm" "$csv"
