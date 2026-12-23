# Kestrel Plugins

Community WebAssembly plugins for [Kestrel](https://github.com/Kestrel-hub/bot).

Every plugin compiles to a standalone `.wasm` file that runs inside Kestrel's `wasmi` sandbox — **no bot rebuild or Rust toolchain is required on the bot host**. The host keeps the Discord token, enforces guild boundaries, and grants only the capabilities declared in each plugin's manifest.

| Plugin | ABI | Capabilities | Enable in Kestrel Dashboard |
| --- | --- | --- | --- |
| [tally](tally/README.md) | v2 | Scoped KV storage, config form | Plugins → WebAssembly apps (`!app tally` / `/app`) |
| [coin](coin/README.md) | v1 | None (stateless) | Plugins → WebAssembly apps (`!app coin` / `/app`) |
| [spam-guard](spam-guard/README.md) | v1 | None (policy) | Moderation → Spam Guard |
| [boost-style](boost-style/README.md) | v1 | None (policy) | Booster perks → Additional name policy |

## Build locally

Use a recent stable Rust toolchain with `rustup` and Python 3. `build.sh` automatically discovers every plugin crate in the workspace, builds all `.wasm` files, computes `dist/SHA256SUMS`, copies each plugin's `README.md`, and generates `dist/kestrel.json`.

```sh
rustup target add wasm32-unknown-unknown
cargo test --workspace --locked
./build.sh
(cd dist && sha256sum -c SHA256SUMS)
```

## Install into Kestrel

From your Kestrel bot checkout, install a reviewed build by its SHA-256 digest (no rebuild required):

```sh
# From a local build:
python3 scripts/install-plugin.py tally "$DIGEST" \
  --file ../kestrel-plugins/dist/tally.wasm \
  --readme ../kestrel-plugins/dist/tally.md

# Or from a GitHub release:
python3 scripts/install-plugin.py tally "$DIGEST" --release Kestrel-hub/plugins@v0.2.0
```

Refresh **Plugins → WebAssembly apps** in the dashboard, review the plugin's declared capabilities, select the digest, fill in any configuration fields, and save.

## Build your own plugin & open a Pull Request

Want to add a plugin for your server — or share it with everyone?

1. Copy [`tally/`](tally/) as an ABI v2 starting point (`kestrel-plugin = { path = "../sdk-v2" }`).
2. Declare your plugin's manifest (`triggers`, `capabilities`, and dashboard `config` fields) and implement `handle(req: &Request) -> Response`.
3. Add the folder name to `members` in [`Cargo.toml`](Cargo.toml) and document it in `<name>/README.md`.
4. Run the checks in [`AGENTS.md`](AGENTS.md) (`cargo fmt --all --check`, `cargo test --workspace --locked`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `./build.sh`).
5. **Open a Pull Request to [`Kestrel-hub/plugins`](https://github.com/Kestrel-hub/plugins)**! Both human contributors and AI coding agents can follow [`AGENTS.md`](AGENTS.md) for the exact ABI limits, security rules, and PR checklist.

```rust
use kestrel_plugin::{Request, Response};

const MANIFEST: &str = r#"{
  "abi": 2,
  "name": "greet",
  "version": "0.1.0",
  "description": "Reply with a customizable greeting.",
  "config": [
    {"key": "message", "label": "Greeting", "kind": "text", "default": "Welcome aboard!"}
  ]
}"#;

pub fn handle(req: &Request) -> Response {
    if req.text.trim() == "help" {
        return Response::reply("Use !app greet");
    }
    Response::reply(req.config_str("message").unwrap_or("Welcome aboard!"))
}

kestrel_plugin::export!(MANIFEST, crate::handle);
```

## Publish your own dashboard catalog

If you host plugins in your own public GitHub repository, commit the contents of `dist/` (`kestrel.json` + `<name>.wasm`) at the root of a branch/commit and share `owner/repo` + the **full 40-character commit SHA** with server owners. They can browse and install directly from Kestrel's **Marketplace** tab.

CI builds artifacts on pushes and pull requests. Pushing a tag starting with `v` creates a draft GitHub release with checksums for review.
