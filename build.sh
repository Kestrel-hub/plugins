#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
cargo build --workspace --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp target/wasm32-unknown-unknown/release/boost_style.wasm dist/boost-style.wasm
cp target/wasm32-unknown-unknown/release/coin.wasm dist/coin.wasm
(cd dist && sha256sum boost-style.wasm coin.wasm >SHA256SUMS)
