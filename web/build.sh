#!/bin/sh
# Builds the browser version into web/dist. Needs: rustup target add wasm32-unknown-unknown,
# and wasm-bindgen-cli at the same version as wasm-bindgen in Cargo.lock:
#   cargo install wasm-bindgen-cli --version <that version> --root target/tools
set -eu
cd "$(dirname "$0")/.."
PATH="$PWD/target/tools/bin:$PATH"
cargo build --profile wasm-release --bin tower-of-exile --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir web/dist --out-name tower_of_exile \
  target/wasm32-unknown-unknown/wasm-release/tower-of-exile.wasm
cp web/index.html web/dist/
