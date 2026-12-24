# Design

## Context

- The full check is already gathered in `./scripts/check.sh`. The tools it needs are Rust (`stable` from `rust-toolchain.toml`, rustfmt, clippy) and OpenSpec.
- The OpenSpec version is written in `OPENSPEC_REQUIRED` in `init.sh`.
- The official OpenSpec install script downloads a standalone executable from GitHub Releases, verifies its checksum, and puts it in `~/.local/bin`. The script's contents have been reviewed, but 2.4.2 has never actually been installed this way.
- The only dependency is `serde_json`, used for tests, and a full compile finishes in a few seconds.

## Goals / Non-Goals

**Goals:**

- Keep the list of checks in one place only (`scripts/check.sh`).
- Keep the OpenSpec version in one place only (`init.sh`).

**Non-Goals:**

- Splitting the checks into separate jobs that run in parallel

## Decisions

### Run `./scripts/check.sh` in a single job

On `ubuntu-latest`, run checkout, Rust setup, OpenSpec installation, and `./scripts/check.sh` in that order. Splitting each check into its own step would make them easier to tell apart on GitHub, but the list of checks would exist in two places, and local and CI checks could drift apart.

### Put the build in `check.sh`

Add `cargo build --locked` between clippy and the tests. Adding it only to CI would make CI differ from the local check. The tests then reuse the same build output, so the added time is small.

### Install OpenSpec with the official install script

Read the `OPENSPEC_REQUIRED` value from `init.sh`, pass it as `OPENSPEC_VERSION`, and add `~/.local/bin` to `GITHUB_PATH`. After installation, fail if `openspec --version` differs from that value. This is the same method the README describes, and it does not need Node.js. Installing with npm was not chosen because the project decided not to use npm.

### Use the runner's rustup for Rust

`rustup toolchain install` reads `rust-toolchain.toml` and prepares the tools. No separate action is used to install Rust. The only external action is GitHub's official `actions/checkout@v7`.

### Limit push runs to `main`

Running on pushes to every branch would run the same checks twice on a branch with an open PR. Working branches pushed without a PR are not checked.

### Do not add a cache

Compiling currently takes a few seconds, so a cache has almost no benefit. If more dependencies make it slow, handle that in a separate change.

### Testing approach

Tests go in `tests/ci.rs`.

- Put fake `openspec` and `cargo` commands first in `PATH`, run `scripts/check.sh`, and confirm that all five checks are called and that the whole check fails if any one of them fails.
- Read the workflow file and confirm the triggers, the `./scripts/check.sh` call, reading and comparing the version from `init.sh`, and the read permission. Do not add a YAML parser. Check that the required lines are present.

Behavior that can only be verified on GitHub is confirmed from actual run logs.

## Risks / Trade-offs

- [Installing the standalone executable may fail in practice] → Confirm it in the CI run of the first PR. If it fails, report the cause and reconsider the installation method.
- [The install script is downloaded from an address without a pinned version] → Give CI read permission only and keep no secrets in it. Verify the executable's version after installation.
- [When `stable` Rust moves to a new version, clippy may fail without any code change] → Fix it when it fails. Pinning the version is out of scope here.
- [CI may fail because of an outage of an external site or GitHub] → Run it again.

## Migration Plan

With the user's permission, push the working branch, open a PR, confirm the CI run, and then merge. To roll back, delete `.github/workflows/ci.yml`.
