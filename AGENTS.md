# rsi-agent

A recursive self-improvement (RSI) agent, built in Rust. OpenSpec manages **what to build and how**, and the harness manages **the order of work and when it counts as done**.

## Startup Workflow

Before writing code, follow these steps in order.

1. Run `./init.sh` to check the tools and run the full check. If it fails, fix that before starting new work.
2. Check the features and their status in `feature_list.json`.
3. Read `progress.md`, then `session-handoff.md` if it has been filled in.
4. Check recent work and active changes with `git log --oneline -5` and `openspec list`.

## Working Rules

- **One feature at a time**: Keep only one feature `in-progress`.
- **Spec first**: Write code that changes behavior only when there is an OpenSpec change approved by the user. After creating a proposal, stop and wait for review.
- **Stay in scope**: Do not do work that is not in the current feature's OpenSpec change. If something seems necessary, tell the user.
- **The user decides the features**: Do not add features that were not requested to `feature_list.json`. Self-improvement is the final goal, and features are built one at a time, starting with the basics.
- **Do not guess**: Ask the user about requirements that have not been decided.
- **No comments in Rust code**: Do not write comments in `.rs` files, including doc comments. Explain with names, tests, and documents. `./scripts/check.sh` fails if it finds a comment.
- **Write in English**: Write new documents, specs, comments in scripts and configuration files, commit messages, and PRs in the repository in English. Only `README.ko.md` is written in Korean. This does not apply to the language used in conversation with the user.
- Update `README.md` (English) and `README.ko.md` (Korean) together so that their content matches.

## Commits and PRs

- Write commit messages and PR titles in the [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) format: `feat: add terminal chat`, `fix(ci): correct version check`. For a breaking change, add `!` before the colon.
- Use only the types `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, and `revert`.
- Do not imitate commit messages from before this rule existed.
- Nobody can push directly to `main`. Open a PR from a working branch, and squash or rebase it once the checks pass.
- Do not merge `main` into a PR branch. Rebase the branch instead. Merge commits fail the check.

## Workflow for One Feature

The names in the OpenSpec column are skills. If your agent does not load skills by itself, read `.agents/skills/<name>/SKILL.md` and follow it.

| Step | OpenSpec | `feature_list.json` |
| --- | --- | --- |
| 1. Register | `openspec-explore` if needed | Add as `not-started` |
| 2. Propose | `openspec-propose` | Record the change name in `change` |
| 3. Approve | The user reviews `openspec/changes/<name>/` | No change |
| 4. Implement | `openspec-apply-change` | `in-progress` |
| 5. Complete | `openspec-archive-change` | `done`, with `evidence` recorded |

## Definition of Done

Change a feature to `done` only when all of these are true.

- [ ] Tests cover every Scenario in the spec.
- [ ] `./scripts/check.sh` passed.
- [ ] The OpenSpec change is archived.
- [ ] The commands that were run and their results are recorded in `evidence`.

## Verification Commands

- `./init.sh`: checks the required tools and runs the full check
- `./scripts/check.sh`: spec validation, rustfmt, clippy, build, and tests (including the harness state check)
- `./scripts/check-commits.sh`: checks commit messages and the PR title. CI runs it on PRs.

## End of Session

1. Make `./scripts/check.sh` pass. If it does not pass, record that in `progress.md`.
2. Update `feature_list.json` and `progress.md`.
3. If the feature is not finished, fill in `session-handoff.md`. If it is finished, reset the file to the empty form.
4. Commit in a clean state so that the next session can start right away with `./init.sh`.
