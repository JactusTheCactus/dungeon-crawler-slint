#!/usr/bin/env bash
set -uo pipefail
cargo +nightly fmt
cargo check
# cargo clean
cargo run
