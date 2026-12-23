#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# Exercise the real workspace with a disposable manifest and lockfile.
tar --exclude=.git --exclude=target --exclude=dist --exclude=extensions -cf "$tmp/work.tar" .
tar -xf "$tmp/work.tar" -C "$tmp"
cd "$tmp"
cargo fetch --locked
plugin() {
    if [ -n "${KESTREL_BIN:-}" ]; then
        "$KESTREL_BIN" plugin "$@"
    else
        cargo run --locked --quiet -p kestrel-tools -- "$@"
    fi
}
plugin new demo-ping
for bad in demo-ping ../escape BadName target; do
    if plugin new "$bad" 2>/dev/null; then exit 1; fi
done
cargo fmt --all --check
plugin test demo-ping
cargo clippy --locked -p demo-ping --all-targets -- -D warnings
plugin build demo-ping
(cd target/kestrel/demo-ping && sha256sum -c SHA256SUMS)
if [ -n "${KESTREL_BIN:-}" ]; then
    export KESTREL_EXTENSIONS="$tmp/extensions"
    plugin install demo-ping
    digest=$(cut -d ' ' -f 1 target/kestrel/demo-ping/SHA256SUMS)
    "$KESTREL_BIN" check-plugin demo-ping "extensions/demo-ping.$digest.wasm" 0.1.0
    cmp target/kestrel/demo-ping/demo-ping.md "extensions/demo-ping.$digest.md"
    printf x >> target/kestrel/demo-ping/demo-ping.wasm
    if plugin install demo-ping --directory rejected; then exit 1; fi
    test ! -e rejected
fi
./build.sh
(cd dist && sha256sum -c SHA256SUMS)
