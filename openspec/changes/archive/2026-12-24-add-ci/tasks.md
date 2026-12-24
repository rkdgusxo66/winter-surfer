# Tasks

## 1. Full check

- [x] 1.1 Add `cargo build --locked` to `scripts/check.sh` and confirm that the build appears in the output
- [x] 1.2 Add tests to `tests/ci.rs` that run `check.sh` with fake `openspec` and `cargo` commands, and confirm that the cases where all five checks succeed and where each check fails in turn pass

## 2. GitHub Actions

- [x] 2.1 Add `.github/workflows/ci.yml` and confirm that the tests from 2.2 pass
- [x] 2.2 Add tests to `tests/ci.rs` that check the triggers, the `./scripts/check.sh` call, reading and comparing the OpenSpec version, and the read permission, and confirm them with `cargo test --test ci`
- [x] 2.3 Add a description of CI and the path `.github/workflows/ci.yml` to `README.md` and `README.ko.md`, and confirm that the two documents have the same content

## 3. Integration checks

- [x] 3.1 With the user's permission, push and open a PR, then confirm from the run log that CI runs automatically and passes, and which OpenSpec version was installed
- [x] 3.2 Confirm that `./scripts/check.sh` passes

## Workflow follow-up

- Archive the change, set `feat-002` to `done` in `feature_list.json`, and record the CI run URL in `evidence`.
- After merging, confirm that CI also runs on the push to `main`.
