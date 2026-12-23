# Tally

Keep lightweight per-server counters using Kestrel's scoped KV storage.

## Commands

- `!app tally add <name>` or `/app name:tally input:add <name>` — increment a counter
- `!app tally sub <name>` — decrement a counter (stops at 0)
- `!app tally get <name>` — check the current count
- `!app tally reset <name>` — remove a counter
- `!app tally list` — list active counters

## Configuration

Configure under **Plugins → WebAssembly apps** after selecting this build:

- **Title prefix** (`label`, optional): heading shown when listing counters.
- **Max counters** (`max_counters`, optional, default `20`): cap on distinct counters (up to `50`).

## Capabilities & Data

- Uses **KV storage** scoped strictly to your server and this plugin (counter names and totals only).
- No network access, no message text stored, and no Discord token access.
