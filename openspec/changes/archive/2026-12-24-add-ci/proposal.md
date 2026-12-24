# Proposal

## Why

Problems are currently found only when each person runs the checks on their own computer, so code that skipped the checks can enter `main`. Before building up features one at a time, have GitHub run the same checks automatically.

## What Changes

- GitHub Actions runs the full check on every push to `main` and whenever a PR is created or updated.
- CI runs the same `./scripts/check.sh` as local development: OpenSpec spec validation, format, clippy, and tests.
- Add a build (`cargo build`) to `./scripts/check.sh`. It also applies to local checks.
- Describe CI in both READMEs.

Out of scope for this change:

- Build cache and dependency security checks (`cargo audit`, `cargo deny`)
- Checks on multiple operating systems or multiple Rust versions
- Releases and deployment
- Branch protection that allows merging only after CI passes

## Capabilities

### New Capabilities

- `continuous-integration`: Automatically checks code pushed to the repository and shows the result on GitHub.

### Modified Capabilities

None.

## Impact

- New files: `.github/workflows/ci.yml`, `tests/ci.rs`
- Modified: `scripts/check.sh`, `README.md`, `README.ko.md`
- External dependencies: the GitHub Actions Ubuntu runner, `actions/checkout`, and the official OpenSpec install script
- The behavior and dependencies of the Rust program do not change.
