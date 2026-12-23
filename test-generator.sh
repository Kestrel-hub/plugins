#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -R Cargo.toml Cargo.lock build.sh new-plugin.py template "$tmp/"
python3 - "$tmp" <<'PYTHON'
from pathlib import Path
import shutil
import sys
import tomllib

for member in tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["members"]:
    shutil.copytree(member, Path(sys.argv[1]) / member)
PYTHON
cd "$tmp"
python3 new-plugin.py demo-ping
for bad in demo-ping ../escape BadName target; do
    if python3 new-plugin.py "$bad" 2>/dev/null; then exit 1; fi
done
cargo fmt --all --check
cargo test --locked -p demo-ping
cargo clippy --locked -p demo-ping --all-targets -- -D warnings
./build.sh
(cd dist && sha256sum -c SHA256SUMS)
if [ -n "${KESTREL_BIN:-}" ]; then
    "$KESTREL_BIN" check-plugin demo-ping dist/demo-ping.wasm 0.1.0
fi
