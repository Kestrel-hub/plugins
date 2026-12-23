# Contributing to Kestrel Plugins (`Kestrel-hub/plugins`)

This repository is the **single, unified WebAssembly plugin catalog** for [Kestrel](https://github.com/Kestrel-hub/bot). Every plugin here compiles to a standalone `.wasm` binary that operators can install and reload on tiny boxes with **zero bot recompilation**.

Both human contributors and coding agents are welcome to build new plugins and open a **Pull Request** to add them to the community catalog.

## Agent workflow

Work in a development checkout without production secrets. Use stable Rust and the wasm32-unknown-unknown target. Run `cargo fetch --locked`
once, then `kestrel plugin new my-command`. This handles steps 1–3 below.
Keep the generated manifest as JSON, update its version with the package, and
retain the package identity test. The default command needs no KV or HTTP.
Use `sdk-v2/src/lib.rs` for actual request and response types. Handle help
without network or persistent storage. Never interpolate untrusted mentions.

Example task for an agent

> Generate a private office-hours plugin using `kestrel plugin new office-hours`. Add a text field
> named hours and return its value for the hours command. Keep KV and HTTP off.
> Test help, missing settings, unexpected events and invalid input. Update the
> manual, run the required checks and report the artifact path, digest and
> capabilities. Leave installation and publishing to the operator.

Run `kestrel plugin test my-command` and `kestrel plugin build my-command`.
Without a bot binary, substitute `cargo run --locked -p kestrel-tools --` for
`kestrel plugin` in new, test and build commands.
For compiled checks run `kestrel check-plugin my-command target/kestrel/my-command/my-command.wasm 0.1.0`
with a v1 host binary. Return the resulting JSON with the test results. For a
private plugin stop after delivering the build. Only submit a PR when requested.

## Quick start: add a new plugin

1. **Choose ABI v2 (recommended for new plugins)**
   - Use `kestrel-plugin = { path = "../sdk-v2" }` and `kestrel_plugin::export!(MANIFEST, crate::handle);`.
   - Use `tally/` as a reference for KV storage.
   - Only use ABI v1 (`kestrel-guest = { path = "../sdk" }`, `#![no_std]`, `kestrel_guest::export!`) for tiny policy hooks (`boost-style`, `spam-guard`) or ultra-minimal stateless commands (`coin`).
2. **Pick a valid plugin name**
   - Lowercase ASCII letters, digits, and hyphens only (`^[a-z][a-z0-9-]{0,31}$`), matching the directory name, `Cargo.toml` `package.name`, and `manifest.name`.
3. **Create the crate and register it**
   - Add `<name>/Cargo.toml` (`crate-type = ["cdylib", "rlib"]`), `<name>/src/lib.rs`, and `<name>/README.md`.
   - Add `"<name>"` to `members` in the root `Cargo.toml`.
   - `build.sh` auto-discovers all cdylib members — no script edits required.
4. **Write a clear `<name>/README.md`** (≤ 8 KiB)
   - Line 1: `# Display Name`
   - Next non-empty line: one-sentence description (extracted into `kestrel.json`).
   - Document commands, configuration fields, declared capabilities, and stored data.
5. **Write deterministic unit tests**
   - Test valid inputs, invalid/unsafe inputs, edge cases, and config limits with `#[test]`.
   - Use `kestrel_plugin::reset_test_kv()` for KV-backed tests on native targets.

## ABI v2 capabilities & host limits

Every ABI v2 plugin embeds a JSON `MANIFEST` returned by `kestrel_manifest()`:

- **Triggers**:
  - `command: true` — invoked via `/app <name> [args]` or `!app <name> [args]` (`event: "command"`).
  - `message: true` — passive message hook (`event: "message"`, KV-only / no HTTP).
  - `poll_minutes: 1..=1440` — scheduled background check (`event: "poll"`), returning `announcements` (embeds/cards verified and deduplicated by the host).
- **Capabilities (default-deny; shown to server owners before activation)**:
  - `kv: true` — isolated SQLite key-value store scoped strictly to `(guild, plugin)`. Limits: 64 keys, key ≤ 128 B, value ≤ 4 KiB.
  - `http: ["api.example.org"]` — allowlisted public HTTPS hosts only (up to 4 hosts, no IPs, no localhost/private ranges, no redirects, max 2 GET calls per invocation, 7 s timeout, 64 KiB response cap).
- **Config fields (`manifest.config`, up to 16 fields)**:
  - Automatically rendered in Kestrel's dashboard under **Plugins → WebAssembly apps**.
  - Supported `kind` values: `"text"`, `"number"`, `"bool"`, `"channel"`, `"role"`.
- **Sandbox limits**:
  - Binary ≤ 1 MiB (`wasm32-unknown-unknown`, release profile strips symbols).
  - Linear memory ≤ 16 MiB, fuel = 5,000,000 per call, input ≤ 64 KiB, output ≤ 16 KiB.
  - No WASI, no filesystem, no raw sockets, no Discord token, no arbitrary imports. Any import outside `kestrel::{kv_get, kv_set, kv_del, http_get, log}` is rejected by the host.

## Required checks before opening a Pull Request

Run all checks from the repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all --check
cargo test --workspace --locked
cargo clippy --workspace --locked --all-targets -- -D warnings
./build.sh
(cd dist && sha256sum -c SHA256SUMS)
```

Do not commit `dist/` or `target/` (both are gitignored). Commit your updated `Cargo.lock` when adding a new workspace member.

## Opening a Pull Request

1. Branch from `main`, keep one plugin (or focused change) per PR.
2. In the PR description, summarize:
   - What the plugin does and how to test it.
   - Any declared capabilities (`kv`, `http` hostnames, `message` hook, `poll_minutes`) and why they're needed.
   - Confirm all checks above passed locally.
3. Open the PR against **`Kestrel-hub/plugins`** (`main`). CI will build the `.wasm` artifact, verify formatting/tests/clippy, and attach the build output for review.
