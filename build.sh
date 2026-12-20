#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
cargo build --workspace --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp target/wasm32-unknown-unknown/release/spam_guard.wasm dist/spam-guard.wasm
cp target/wasm32-unknown-unknown/release/boost_style.wasm dist/boost-style.wasm
cp target/wasm32-unknown-unknown/release/coin.wasm dist/coin.wasm
(cd dist && sha256sum spam-guard.wasm boost-style.wasm coin.wasm >SHA256SUMS)
# Publish the contents of dist/ at the root of a catalog snapshot.
python3 - <<'PY'
from pathlib import Path
import json
plugins = []
for line in Path('dist/SHA256SUMS').read_text().splitlines():
    digest, filename = line.split()
    name = Path(filename).stem
    readme = Path(name, 'README.md').read_text(encoding='utf8').strip()
    if len(readme.encode()) > 8192:
        raise ValueError(f'{name} README exceeds 8 KiB')
    Path('dist', name + '.md').write_text(readme, encoding='utf8')
    plugins.append(dict(name=name, version='0.1.0', sha256=digest,
                        description=readme.splitlines()[1][:180], readme=readme))
catalog = json.dumps(plugins, ensure_ascii=False, indent=2).encode()
if len(catalog) > 32768:
    raise ValueError('Catalog exceeds 32 KiB')
Path('dist/kestrel.json').write_bytes(catalog)
PY
