#!/usr/bin/env python3
"""Generate a command-only ABI v2 plugin in this workspace."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tomllib

root = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("name")
name = parser.parse_args().name
if not re.fullmatch("[a-z][a-z0-9-]{0,31}", name):
    parser.error("use 1-32 lowercase ASCII letters, digits or hyphens, starting with a letter")
workspace = root / "Cargo.toml"
lock = root / "Cargo.lock"
original = workspace.read_text()
locked = lock.read_bytes()
members = tomllib.loads(original)["workspace"]["members"]
dest = root / name
if name in members or dest.exists() or dest.is_symlink() or name in {"dist", "target"}:
    parser.error("name already in use or reserved")
updated, count = re.subn(r"(?ms)^members\s*=\s*\[.*?\]", "members = " + json.dumps(members + [name]), original)
if count != 1:
    parser.error("expected one workspace members array")
dest.mkdir()
try:
    (dest / "src").mkdir()
    for file in ("Cargo.toml", "manifest.json", "src/lib.rs", "README.md"):
        template = root / "template" / (file + ".in" if file == "Cargo.toml" else file)
        (dest / file).write_text(template.read_text().replace("@name@", name))
    workspace.write_text(updated)
    # Resolve only against the local cache and preserve existing locked versions.
    subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1"],
                   cwd=root, stdout=subprocess.DEVNULL, check=True)
except BaseException:
    workspace.write_text(original)
    lock.write_bytes(locked)
    shutil.rmtree(dest)
    raise
print(f"Created {name}. Run cargo test --locked -p {name} and ./build.sh")
