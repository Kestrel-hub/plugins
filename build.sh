#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
cargo build --workspace --locked --release --target wasm32-unknown-unknown
rm -rf dist
mkdir -p dist

# Auto-discover all workspace plugin crates (every member except "sdk"),
# verify size limits, write SHA256SUMS, copy manuals, and emit dist/kestrel.json.
python3 - <<'PY'
from pathlib import Path
import hashlib
import json
import tomllib

workspace = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf8"))
members = workspace["workspace"]["members"]
release_dir = Path("target/wasm32-unknown-unknown/release")
dist = Path("dist")

sums = []
plugins = []
for member in sorted(members):
    manifest = tomllib.loads((Path(member) / "Cargo.toml").read_text(encoding="utf8"))
    if "cdylib" not in manifest.get("lib", {}).get("crate-type", []):
        continue
    pkg = manifest["package"]
    name = pkg["name"]
    version = pkg.get("version", "0.1.0")
    wasm_src = release_dir / f"{name.replace('-', '_')}.wasm"
    if not wasm_src.is_file():
        raise FileNotFoundError(f"Expected compiled guest at {wasm_src}")
    body = wasm_src.read_bytes()
    if len(body) > 1024 * 1024:
        raise ValueError(f"{name}.wasm exceeds 1 MiB ({len(body)} bytes)")
    wasm_dst = dist / f"{name}.wasm"
    wasm_dst.write_bytes(body)
    digest = hashlib.sha256(body).hexdigest()
    sums.append(f"{digest}  {name}.wasm\n")

    readme_path = Path(member) / "README.md"
    readme = readme_path.read_text(encoding="utf8").strip()
    if len(readme.encode()) > 8192:
        raise ValueError(f"{name} README exceeds 8 KiB")
    (dist / f"{name}.md").write_text(readme, encoding="utf8")

    lines = [line.strip() for line in readme.splitlines() if line.strip() and not line.startswith("#")]
    description = (lines[0] if lines else name)[:180]
    plugins.append({
        "name": name,
        "version": version,
        "sha256": digest,
        "description": description,
        "readme": readme,
    })

(dist / "SHA256SUMS").write_text("".join(sums), encoding="utf8")
catalog = json.dumps(plugins, ensure_ascii=False, indent=2).encode()
if len(catalog) > 32768:
    raise ValueError("Catalog exceeds 32 KiB")
(dist / "kestrel.json").write_bytes(catalog)
print(f"Built {len(plugins)} plugins: {', '.join(p['name'] for p in plugins)}")
PY
