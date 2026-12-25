# Design

## Context

- `./scripts/check.sh` runs five checks, the last of which is `cargo test`. CI runs the same script, so a new test is enforced locally and in CI without changing either.
- The Rust tests contain shell scripts and URLs inside strings, so searching for comment characters is not enough.

## Goals / Non-Goals

**Goals:**

- Report no false positives, because there is no way to allow an individual comment.

**Non-Goals:**

- Judging whether a comment is useful

## Decisions

### Find comments with the lexer of the Rust compiler

Use `ra-ap-rustc_lexer`, the published copy of the compiler's own lexer, and report every `LineComment` and `BlockComment` token. A trial found the 18 comments listed in the proposal with no false positives, and handled nested block comments, raw strings, and URLs in strings. A first build took about 2 seconds and needs no C compiler.

Alternatives considered:

- **Regular expressions**: no dependencies, but they cannot reliably tell a comment from a string.
- **Clippy or rustc lints**: no lint forbids all comments.
- **`syn`**: it drops ordinary comments before they can be seen.
- **`tree-sitter`**: it also finds them, but it compiles C code and its main advantage, support for many languages, is not needed.

### Put the check in `tests/comments.rs`

The finder is a function that takes the text of a file and returns the line numbers of the comments, so that each Scenario can be tested with short samples. One more test applies it to the repository. The crate is a `dev-dependency` and does not become part of the program. The samples are Rust strings, so the check does not report itself.

A separate script or CI job was considered, but it would add a sixth check and a second place to maintain.

### List files with Git

Use `git ls-files --cached --others --exclude-standard`, skip paths that no longer exist, and keep `.rs` files outside the two skills directories. New files are therefore checked before they are committed, and build output is ignored. Dependency crates are stored outside the repository, so they are never listed.

### Keep the reasons that comments hold today

Most of the 18 comments repeat what the code says and are deleted. The format of archived change names in `tests/harness.rs` moves into the name of the function that strips the date. The `#[ignore = "requires cog"]` attributes already say why those tests are skipped.

### State the rule only in `CLAUDE.md`

`CLAUDE.md` gets a working rule that forbids comments in Rust code, and "code comments" becomes "comments in scripts and configuration files" in its language rule. The user decided that the READMEs do not need the rule.

## Risks / Trade-offs

- [A reason that only a comment could explain has no place next to the code] → Use a name, a test, or the design of the change. If an exception is ever needed, it is decided in a new change.
- [The lexer crate has no stability guarantee, and its interface can change between versions] → `Cargo.lock` pins the version, and only one small function uses it.
