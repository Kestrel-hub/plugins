#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
cargo build --workspace --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp target/wasm32-unknown-unknown/release/boost_style.wasm dist/boost-style.wasm
cp target/wasm32-unknown-unknown/release/coin.wasm dist/coin.wasm
(cd dist && sha256sum boost-style.wasm coin.wasm >SHA256SUMS)
# Publish the contents of dist/ at the root of a catalog snapshot.
cat >dist/kestrel.json <<JSON
[
  {"name":"coin","version":"0.1.0","description":"Flip a coin with !app coin.","sha256":"$(awk '$2 == "coin.wasm" {print $1}' dist/SHA256SUMS)"},
  {"name":"boost-style","version":"0.1.0","description":"Apply extra checks to personal booster role names.","sha256":"$(awk '$2 == "boost-style.wasm" {print $1}' dist/SHA256SUMS)"}
]
JSON
