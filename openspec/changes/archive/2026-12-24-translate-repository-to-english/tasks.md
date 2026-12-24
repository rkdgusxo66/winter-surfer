# Tasks

## 1. Code, scripts, and CI

- [x] 1.1 Translate `tests/harness.rs`, `tests/ci.rs`, `tests/commits.rs`, `src/main.rs`, and `Cargo.toml`, keep every test case, and verify that `cargo test --locked` passes
- [x] 1.2 Translate `init.sh`, `scripts/check.sh`, `scripts/check-commits.sh`, and both workflow files, and verify that `./init.sh` and `cargo test --locked --test ci --test commits` pass
- [x] 1.3 Verify that the real `cog` tests pass with `cargo test --locked --test commits -- --ignored`, locally or in the pull request's CI

## 2. Specs and documents

- [x] 2.1 Translate `openspec/config.yaml`, the main spec, the active change, and the archived change, and verify that `openspec validate --all --strict` passes and the counts of requirements, scenarios, and tasks are unchanged
- [x] 2.2 Translate `CLAUDE.md`, `feature_list.json`, `progress.md`, and `session-handoff.md`, and verify that `cargo test --locked --test harness --test commits` passes
- [x] 2.3 Update the link label in `README.md` and remove the outdated sentence from both READMEs, and verify that the two documents still match

## 3. Integration checks

- [x] 3.1 Search all tracked and new files for Korean characters and verify that only `README.ko.md` contains any
- [x] 3.2 Verify that `./scripts/check.sh` passes

## Workflow follow-up

- Show the diff to the user and get permission before committing and pushing.
- Archive the change, set `feat-004` to `done`, record the evidence, and run `./scripts/check.sh` again.
