# Tasks

## 1. Comment finder

- [x] 1.1 Add `ra-ap-rustc_lexer` to `dev-dependencies` and the finder to `tests/comments.rs`, and test with short samples every comment form in the `comment-policy` spec and comment characters inside strings
- [x] 1.2 Add the file listing and the failure report, and test in a temporary Git repository that new `.rs` files are covered, that the skills directories, ignored build output, and other file types are not, and that comments in two files are both reported with path and line

## 2. Existing comments and rules

- [x] 2.1 Remove the 18 comments, moving the reason listed in the design into a name, and confirm that the existing tests still pass, including `cargo test --locked --test commits -- --ignored` with the real `cog`
- [x] 2.2 Add the test that applies the check to the repository, and confirm that it passes and that temporarily adding a comment makes `./scripts/check.sh` fail with its path and line
- [x] 2.3 State the rule in `CLAUDE.md`, and test that it is there

## 3. Integration check

- [x] 3.1 Confirm that `./scripts/check.sh` passes

## Workflow follow-up

- With the user's permission, push and open a PR, and confirm that CI passes.
- Archive the change, set `feat-005` to `done` in `feature_list.json`, and record the `evidence`. Run `./scripts/check.sh` again after archiving.
