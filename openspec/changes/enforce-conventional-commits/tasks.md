# Tasks

## 1. Commit message check

- [x] 1.1 Add `scripts/check-commits.sh`, and use a fake `cog` in `tests/commits.rs` to confirm that the range and title are passed on, that a commit failure and a title failure each fail the check, and that shell syntax in the title is not executed
- [x] 1.2 Add `#[ignore]` tests that use the real `cog` and a temporary Git repository to check the message, type, and commit range Scenarios of the `commit-convention` spec, and confirm that they pass with `cargo test --test commits -- --ignored`
- [x] 1.3 Add `.github/workflows/commits.yml`, and confirm the triggers, read permission, checksum verification, and passing the title as an environment variable in `tests/commits.rs`

## 2. Skill and documentation

- [x] 2.1 Add the `git-commit` skill and its license, record the source in `skills-lock.json`, and compare the content with the original to confirm that they are the same
- [x] 2.2 Document the commit format, types, PR workflow, and skill source in `CLAUDE.md` and both READMEs, and confirm in `tests/commits.rs` that the format and the 11 types are in all three documents and that the skill files exist

## 3. Integration checks

- [x] 3.1 Confirm that `./scripts/check.sh` passes
- [ ] 3.2 With the user's permission, push and open a PR, then confirm that both checks pass. Also confirm that temporarily changing the PR title to an invalid format makes the check fail, and that restoring it makes the check pass without a new commit
- [ ] 3.3 Enable the `main` ruleset and confirm the settings in the `main-protection` spec with `gh api repos/rkdgusxo66/winter-surfer/rules/branches/main` and a ruleset query. Without the required permission, give the user the setup steps and confirm after they enable it

## Workflow follow-up

- In the same PR, archive the change, set `feat-003` to `done` in `feature_list.json`, and record the `evidence`. Run `./scripts/check.sh` again after archiving.
- Before merging, check with the user about GitHub's email privacy setting.
