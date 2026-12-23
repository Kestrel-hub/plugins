#!/bin/sh
set -eu
cd "$(dirname "$0")"
exec cargo run --locked --quiet -p kestrel-tools -- build
