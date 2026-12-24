# Design

## Context

- The existing CI (`.github/workflows/ci.yml`) runs `./scripts/check.sh` in a single job, `check`. It does not run when a PR title is edited.
- The repository is public, and rulesets are available for public repositories on free accounts. There is currently no ruleset or branch protection.
- By default, a squash merge in this repository uses the commit title if there is one commit and the PR title if there are several. Both therefore need to be checked.
- The commits so far do not follow the Conventional Commits format.

## Goals / Non-Goals

**Goals:**

- Leave the format check to an existing tool instead of implementing it.
- Do not add to the tools needed for local development.

**Non-Goals:**

- Style checks such as title length, trailing periods, and capitalization

## Decisions

### Use `cocogitto` 7.0.0 as the checking tool

Two Rust tools were compared with the same messages in a temporary repository.

| Message | `cocogitto` 7.0.0 | `committed` 1.1.12 |
| --- | --- | --- |
| `feat: add terminal chat` | Pass | Pass |
| `Add CI`, `feature: add` | Fail | Fail |
| `feat:add` (no space) | Fail | **Pass** |
| `fix(ci): description.` (trailing period) | Pass | Fail (can be turned off) |
| Body on the line right after the title | **Pass** | Fail |

`cocogitto` is chosen because it is stricter about the first line, which is the core of the format, and because the 11 required types are its defaults, so no configuration file is needed. Both tools accept capitalized types such as `Feat:`.

### Download the tool with a pinned version and checksum

Download the `x86_64-unknown-linux-musl` executable from GitHub Releases and verify its SHA-256. The official `cocogitto-action` checks only the full history or the commits since the last tag, which does not fit the range of a PR. `cargo install` is slow because it compiles every time.

### Use a separate workflow, `commits.yml`

Run the job `commits` on the `pull_request` events `opened`, `synchronize`, `reopened`, and `edited`. Putting it in `ci.yml` would rerun the full check every time the title or body is edited. Grant only the `contents: read` permission.

### Put the check logic in `scripts/check-commits.sh`

The script takes the base commit, the head commit, and the PR title as environment variables and runs `cog check <base>..<head>` and `cog verify --file -`. If one fails, it still runs the other, to show all problems at once. Anyone can write a PR title, so it is never inserted directly into `run` in the workflow and is passed only through an environment variable and standard input. Checkout uses `fetch-depth: 0` to fetch history back to the base commit.

### Testing approach

Tests go in `tests/commits.rs`.

- Local and full check: use a fake `cog` to confirm the range and title that are passed and that failures are reported, and check the triggers and permissions in the workflow file, `CLAUDE.md`, and the skill files.
- Commit check job: use the real `cog` and a temporary Git repository to check the message examples in the spec. These tests need `cog`, so they are marked `#[ignore]` and run in the `commits` job with `cargo test --locked --test commits -- --ignored`.

Title edits and the ruleset, which can only be verified on GitHub, are confirmed with a real PR and API queries.

### Protect `main` with a single ruleset

- The target is the default branch, and the bypass list is empty.
- A PR is required, with 0 required approvals. If approval were required in a repository used by one person, they could not merge their own PRs.
- The required checks are `check` and `commits` from GitHub Actions. A PR is not required to be up to date with the latest `main`.
- Only squash and rebase merges are allowed. The default title of a merge commit, `Merge pull request ...`, does not follow the format.
- Force pushes and deletion are blocked.

The metadata rules that let GitHub check the message format directly are not used. That is left to CI.

### Copy the skill unchanged

Take `skills/git-commit/SKILL.md` from commit `a8940549dcf7258a2cdaa0b7fc9a9ac7fceec466`, put it in `.claude/skills/git-commit/`, include the MIT license file, and record the source in `skills-lock.json`. A review of its content found the following.

- The skill is used when the user asks for a commit, and it does not push without a request. It does not put tool names or co-authors in the message.
- If the repository's rules differ from the skill, the skill follows the repository's rules. However, it also looks for rules in recent commits, so the rules are stated clearly in `CLAUDE.md` to keep it from imitating the old format.
- The skill says to write in the English imperative mood, so `CLAUDE.md` states that Korean descriptions are allowed.

## Risks / Trade-offs

- [If someone edits the message on the merge screen, CI cannot check it] → Keep the default message when merging.
- [`Revert "..."` from GitHub's Revert button and merge commits from the `Update branch` button fail] → Change the former to `revert: description`, and update branches by rebasing.
- [With direct pushes blocked, every commit enters `main` through a GitHub merge, which may leave the account's public email address as the author] → Turn on GitHub's email privacy setting before the first merge.
- [Urgent fixes are also blocked during a CI or GitHub outage] → An administrator temporarily turns off the ruleset.

## Migration Plan

1. With permission, push the working branch and open a PR. The new format applies from this PR on.
2. Once both checks pass, enable the ruleset. Making the checks required before they have ever run would block merging.
3. Query the rules to confirm them, then merge.

To roll back, turn off the ruleset first and then delete `commits.yml`.
