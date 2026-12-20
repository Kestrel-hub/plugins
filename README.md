# Kestrel plugins

Small Rust programs that run in the [Kestrel host](https://github.com/Kestrel-hub/bot). The bot keeps its Discord credentials and owns all network calls. A new guest build does not require a bot rebuild.

| Example | Input | Output | Enable in Plugins |
| --- | --- | --- | --- |
| [coin](coin/src/lib.rs) | Arguments after `!app coin` | Heads, Tails or help | WebAssembly apps |
| [spam-guard](spam-guard/README.md) | Normalized message | Scam pattern label | Moderation → Spam Guard |
| [boost-style](boost-style/src/lib.rs) | Proposed cosmetic role name | allow or deny | Booster perks → Additional name policy |

## Build and install

Use a recent stable Rust toolchain with rustup and Python 3. The build embeds each plugin’s README.md in kestrel.json and emits a matching .md file for local installs. Build on a development machine. Review source before running any build scripts.

```sh
rustup target add wasm32-unknown-unknown
cargo test --workspace --locked
./build.sh
cat dist/SHA256SUMS
```

From the bot checkout, substitute the reviewed digest and the path to the compiled file.

```sh
python3 scripts/install-plugin.py coin "$DIGEST" --file ../plugins/dist/coin.wasm --readme ../plugins/dist/coin.md
```

Refresh the dashboard, choose a build under WebAssembly apps, enable the plugin and save. Test with `!app coin help`. To upgrade, install the next digest alongside the previous build. Select the earlier build to roll back. Keep files used by live configurations and saved revisions.

## Write a command

Copy the coin crate, change its package name, add it to the workspace members and include its output in build.sh. Use a lowercase name starting with a letter and at most 32 ASCII letters, digits or hyphens. Cargo converts hyphens to underscores in binary filenames. Restore the hyphens in the distribution filename.

```rust
#![cfg_attr(target_arch = "wasm32", no_std)]
pub fn greet(text: &str, _seed: u32) -> &'static str {
    match text {
        "help" => "Use !app greet",
        _ => "Welcome aboard!",
    }
}
kestrel_guest::export!(crate::greet);
```

The [SDK](sdk/src/lib.rs) exports memory, `kestrel_input() -> i32` and `kestrel_v1(length: i32, seed: i32) -> i64`. The host writes up to 1,024 UTF-8 bytes to the input offset. The result packs the output offset in the upper 32 bits and byte count in the lower 32 bits. Return stable storage with up to 1,500 UTF-8 bytes. The host probes command guests with help and policy guests with Test on activation. The seed is predictable. Never use it for security or wagers.

Each call uses a fresh instance, 250,000 fuel units, one linear memory up to 2 MiB and at most one table of 256 elements. The binary limit is 256 KiB. Imports, WASI, persistent state, host functions and dashboard scripts are unavailable. Text may contain links or Discord formatting. Review guest behavior before enabling it. Only the literal allow passes the optional name policy. The host always applies its own checks first.

CI builds artifacts on pushes and pull requests. A tag starting with v creates a draft release with checksums for review.

## Publish a dashboard catalog

The build writes a catalog snapshot to `dist/`. Put its contents at the root of a public GitHub repository or distribution branch. Share the repository name and **full 40-character commit SHA** with administrators. The dashboard never needs a GitHub token. For private repositories use the authenticated CLI installer on the bot host.

A snapshot contains `kestrel.json` and one `NAME.wasm` per entry. Each entry has a lowercase name, display version (up to 32 bytes), description (up to 300 bytes) and full lowercase SHA-256 of the compiled guest. The manifest must be a JSON array of 1–24 unique entries, at most 32 KiB. Files must be ordinary Git blobs. Git LFS pointers and redirects are unsupported.

Add new guests to the workspace and update both the build and manifest in `build.sh`. Verify the checksums in the output directory with `sha256sum -c SHA256SUMS`. Publish a new commit for each update. Keep previous commits available for operators who pin earlier builds.
