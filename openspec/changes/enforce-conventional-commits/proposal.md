# Proposal

## Why

There is no set format for commit messages, so it is hard to tell from the history alone whether a commit adds a feature or fixes something. Before building up features one at a time, adopt the [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) format and keep commits that do not follow it out of `main`.

## What Changes

- When a PR is created or updated, and when its title is edited, CI checks every commit message in the PR and the PR title.
- The format is `feat: description` or `fix(ci): description`. Descriptions may be written in Korean. Commits already in `main` are not checked.
- **BREAKING** Nobody can push directly to `main`. Even small fixes must go through a PR and pass CI before they are merged. Administrators are no exception. Approval from another person is not required.
- Add the `git-commit` skill ([github/awesome-copilot](https://github.com/github/awesome-copilot/tree/main/skills/git-commit), MIT), used for creating commits, to the repository.
- Document the commit rules and the PR workflow in `CLAUDE.md` and both READMEs.

Out of scope for this change:

- Rewriting existing commit messages
- Git hooks that block commits locally
- Automatic generation of changelogs and version numbers
- Checks on commit authors and email addresses

## Capabilities

### New Capabilities

- `commit-convention`: Automatically checks that the commit messages and title of a PR follow the set format.
- `main-protection`: Lets only PRs that pass the checks into `main`.

### Modified Capabilities

None. The full check in the existing `continuous-integration` stays as it is.

## Impact

- New files: `.github/workflows/commits.yml`, `scripts/check-commits.sh`, `tests/commits.rs`, `.claude/skills/git-commit/`
- Modified: `skills-lock.json`, `CLAUDE.md`, `README.md`, `README.ko.md`
- GitHub repository settings: a ruleset for `main` is added
- External dependency: `cocogitto`, a Rust tool used only in CI. It does not need to be installed locally.
- The behavior and dependencies of the Rust program do not change.
