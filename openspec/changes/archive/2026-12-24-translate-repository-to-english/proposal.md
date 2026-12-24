# Proposal

## Why

The repository's writing language is now English, but most files written before that rule are still in Korean. Mixed languages make an open source repository harder to read and contribute to, so the remaining Korean content is translated now, while the repository is still small.

## What Changes

- Translate all remaining Korean text in the 26 affected files into English, without changing its meaning:
  - Agent instructions and harness state: `CLAUDE.md`, `feature_list.json`, `progress.md`, `session-handoff.md`
  - OpenSpec files: `openspec/config.yaml`, the `continuous-integration` spec, the active change `enforce-conventional-commits`, and the archived change `add-ci`
  - Scripts and CI: messages, comments, and display names in `init.sh`, `scripts/`, and `.github/workflows/`
  - Rust: comments, messages, and test data in `src/` and `tests/`, and the description in `Cargo.toml`
- In `README.md`, change the label of the link to `README.ko.md` to `Korean`.
- Remove the sentence about earlier files still being in Korean from both READMEs.

Out of scope:

- `README.ko.md` stays in Korean. Only the outdated sentence is removed.
- Existing commit messages and pull requests are not rewritten.
- No new rules, features, or checks are added, including an automated check for Korean text.
- The unfinished work of `feat-003` (the `main` ruleset, the attribution rule, and archiving) is not completed here.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. Requirements and scenarios are translated without changing their behavior, so this change sets `skip_specs: true`.

## Impact

- 26 files with Korean text, plus `README.ko.md`.
- CI display names change. The job IDs `check` and `commits`, which the planned `main` ruleset requires, stay the same.
- Program behavior, dependencies, and the checks that run do not change.
