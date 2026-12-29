# Tasks

## 1. Layout check

- [x] 1.1 Add the layout check to `tests/agents.rs`, and test in temporary directories every failure Scenario of the `agent-compatibility` spec: extra text in `CLAUDE.md`, a skill stored only in `.claude/skills/`, a missing link, and a slash command in a document

## 2. Rules

- [x] 2.1 Move the rules to `AGENTS.md`, reduce `CLAUDE.md` to the import, and make `tests/commits.rs` and `tests/comments.rs` read `AGENTS.md`. Compare the old and new text to confirm that only the skill names and the line about the skills directory changed
- [x] 2.2 Name the skills instead of the slash commands in `AGENTS.md` and both READMEs, and confirm with the layout check that no slash command is left
- [x] 2.3 Change `CLAUDE.md` to `AGENTS.md` and the Claude Code session to any agent in the `commit-convention` spec of `enforce-conventional-commits`, and confirm that `openspec validate --all --strict` passes

## 3. Skills

- [x] 3.1 Move `git-commit` and `harness-creator` to `.agents/skills/` and link them from `.claude/skills/`. Confirm that Git reports the files as moved without edits and that `openspec update --dry-run` reports no change to the repository
- [x] 3.2 Add the test that applies the layout check to the repository, and confirm that it passes

## 4. Integration check

- [x] 4.1 Confirm that Codex includes the rules and all 9 skills with `codex debug prompt-input`, and that Claude Code finds the same rules and skills
- [x] 4.2 Confirm that `./scripts/check.sh` passes

## Workflow follow-up

- With the user's permission, push and open a PR, and confirm that CI passes.
- Archive the change, set `feat-006` to `done` in `feature_list.json`, and record the `evidence`. Run `./scripts/check.sh` again after archiving.
