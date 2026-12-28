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

Use stable Rust with `rustup`. The Rust packager behind `./build.sh` automatically discovers every plugin crate in the workspace, builds all `.wasm` files, computes `dist/SHA256SUMS`, copies each plugin's `README.md`, and generates `dist/kestrel.json`.

```sh
rustup target add wasm32-unknown-unknown
cargo test --workspace --locked
./build.sh
(cd dist && sha256sum -c SHA256SUMS)
```

## Install into Kestrel

Install the CLI once on a development machine with `cargo install --locked --path .` from the Kestrel **bot** checkout. From this **plugins** checkout, point the installer at your bot’s extensions directory. Use a trusted catalog and compare its digest with the reviewed release.

~~~sh
export KESTREL_EXTENSIONS=/path/to/bot/extensions
kestrel plugin install tally --dist dist --sha256 "$DIGEST"
~~~

The installer checks the catalog, digest, ABI and offline probe before writing the pinned WASM and manual. It needs neither Cargo nor Discord credentials. The destination defaults to `./extensions` in the current working directory. Use `--directory DIR` to override it.

Refresh **Plugins → WebAssembly apps** in the dashboard, review the plugin's declared capabilities, select the digest, fill in any configuration fields, and save.

## Build your own plugin & open a Pull Request

Want to add a plugin for your server — or share it with everyone?

From a trusted checkout on a development machine, run

~~~sh
rustup target add wasm32-unknown-unknown
cargo fetch --locked
kestrel plugin new demo-ping
kestrel plugin test demo-ping
kestrel plugin build demo-ping
kestrel plugin install demo-ping --directory /path/to/bot/extensions
~~~

A single build produces `target/kestrel/demo-ping/` and leaves the shared catalog alone. Run `kestrel plugin build` without a name to regenerate all of `dist/`. Without the bot binary, use `cargo run --locked -p kestrel-tools -- new demo-ping` and the equivalent `test` and `build` commands. Installation requires the host for ABI validation.

1. Edit `demo-ping/src/lib.rs` and `demo-ping/manifest.json`. The generator registers the crate and updates the lockfile offline. See [tally](tally/) for persistent counters.
2. Declare your plugin's manifest (`triggers`, `capabilities`, and dashboard `config` fields) and implement `handle(req: &Request) -> Response`.
3. Keep the version in sync with the crate and document behavior in `<name>/README.md`.
4. Run the checks in [`AGENTS.md`](AGENTS.md) (`cargo fmt --all --check`, `cargo test --workspace --locked`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `./build.sh`).
5. For private use, [review and install locally](#install-into-kestrel). To contribute, **open a Pull Request to [`Kestrel-hub/plugins`](https://github.com/Kestrel-hub/plugins)**! Both human contributors and AI coding agents can follow [`AGENTS.md`](AGENTS.md) for the exact ABI limits, security rules, and PR checklist.

```rust
use kestrel_plugin::{Request, Response};

const MANIFEST: &str = r#"{
  "abi": 2,
  "name": "greet",
  "version": "0.1.0",
  "description": "Reply with a customizable greeting.",
  "triggers": {"command": true},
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

The official catalog for this repository is published at the root of the [`catalog`](https://github.com/Kestrel-hub/plugins/tree/catalog) branch (`kestrel.json`, `SHA256SUMS`, `*.wasm`, and `*.md`) on every push to `main`. History on `catalog` is append-only so pinned 40-character commit SHAs remain immutable.

If you host plugins in your own public GitHub repository, commit the contents of `dist/` (`kestrel.json` + `<name>.wasm`) at the root of a branch/commit and share `owner/repo` + the **full 40-character commit SHA** with instance operators. They can browse and install directly from Kestrel's **Marketplace** tab.

CI builds artifacts on pushes and pull requests, updates the `catalog` branch on pushes to `main`, and creates a draft GitHub release with checksums when pushing a tag starting with `v`.
