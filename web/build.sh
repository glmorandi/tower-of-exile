#!/bin/sh
# Builds the browser version into web/dist. Usage: web/build.sh [profile], default wasm-release;
# use wasm-dev for fast iteration. Needs: rustup target add wasm32-unknown-unknown,
# and wasm-bindgen-cli at the same version as wasm-bindgen in Cargo.lock:
#   cargo install wasm-bindgen-cli --version <that version> --root target/tools
set -eu
profile="${1:-wasm-release}"
cd "$(dirname "$0")/.."
PATH="$PWD/target/tools/bin:$PATH"
cargo build --profile "$profile" --bin tower-of-exile --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir web/dist --out-name tower_of_exile \
  "target/wasm32-unknown-unknown/$profile/tower-of-exile.wasm"
cp web/index.html web/dist/
