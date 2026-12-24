#!/bin/bash
# 전체 검사: 스펙, 형식, 린트, 테스트. 하네스 상태 검사는 tests/harness.rs에 있다.
set -euo pipefail
cd "$(dirname "$0")/.."

openspec validate --all --strict
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
