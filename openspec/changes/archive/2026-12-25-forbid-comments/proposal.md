# Proposal

## Why

Comments can drift from the code they describe, and nothing checks that they are still true. Forbid them in this repository's Rust code and let CI enforce the rule, so that names, tests, and documents carry the explanation instead.

## What Changes

- **BREAKING** The full check fails if the repository's own Rust code (`.rs`), including tests, contains a comment, so CI fails too. The failure lists every comment with its file and line.
- Every kind of comment counts: whole-line comments, comments after code, block comments, and doc comments (`///`, `//!`, `/** */`). There is no marker that allows an individual comment.
- Comment characters inside strings are not comments.
- The 18 comments that exist today in 4 Rust files are removed. Reasons that the code does not show are moved into names first.
- `CLAUDE.md` states the rule.

Out of scope for this change:

- Shell scripts, YAML and TOML files, including the workflows, and Markdown
- External code, such as dependency crates, and the skills in `.claude/skills/` and `.agents/skills/`
- Documentation written as a Rust attribute (`#[doc = "..."]`)
- Automatic removal of comments

## Capabilities

### New Capabilities

- `comment-policy`: Keeps comments out of the repository's own Rust code and reports where they are.

### Modified Capabilities

None. The check runs as one of the tests, so the five checks in `continuous-integration` stay as they are.

## Impact

- New file: `tests/comments.rs`
- Comments removed: `src/main.rs`, `tests/ci.rs`, `tests/commits.rs`, `tests/harness.rs`
- Modified: `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`
- Dependency: `ra-ap-rustc_lexer`, used only by tests
- The behavior and dependencies of the Rust program do not change.
