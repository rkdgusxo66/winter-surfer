#!/bin/bash
# Full check: specs, format, lint, build, and tests. The harness state check is in tests/harness.rs.
set -euo pipefail
cd "$(dirname "$0")/.."

openspec validate --all --strict
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
cargo test --locked
