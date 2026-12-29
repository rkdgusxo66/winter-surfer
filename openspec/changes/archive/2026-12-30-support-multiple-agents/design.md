# Design

## Context

- The seven OpenSpec skills are already in `.agents/skills/` and linked from `.claude/skills/`. Only `git-commit` and `harness-creator` are stored in `.claude/skills/`.
- Codex, Cursor, and GitHub Copilot document `.agents/skills/` as a project skill location. Claude Code uses `.claude/skills/`.
- Claude Code reads `AGENTS.md` directly since v2.1.277, but only when there is no `CLAUDE.md`, and some sessions cannot do it.
- Codex 0.180.0 was run on the current repository and on a trial copy with this layout, and the prompt it builds was compared. Today it has none of the rules and 7 of the 9 skills. In the trial copy it had the rules and all 9 skills. `openspec update` left the trial copy unchanged.

## Goals / Non-Goals

**Goals:**

- Need no work in this repository to add another agent that reads the shared locations.

**Non-Goals:**

- Hiding the differences between agents in permissions, hooks, or subagents

## Decisions

### Keep `CLAUDE.md` as a one-line import

`CLAUDE.md` contains only `@AGENTS.md`. This works in every Claude Code version and session.

Alternatives considered:

- **Delete `CLAUDE.md`**: one file less, but older versions and some sessions would silently start without the rules.
- **Link `CLAUDE.md` to `AGENTS.md`**: also works, but on Windows a link can be checked out as a text file that holds only the path.
- **Generate one file per agent**: needs a generator and lets the copies drift apart.

### Move the skills and link them back

Use the layout that OpenSpec already created: the files in `.agents/skills/`, and a relative link of the same name in `.claude/skills/`. The files are moved without edits, so `skills-lock.json` stays correct.

### Name skills instead of commands

The workflow table and the READMEs say `openspec-propose` rather than `/openspec-propose`. Claude Code starts it with `/`, and Codex with `$`, but every agent can be asked for a skill by name. `AGENTS.md` adds one line for agents that do not load skills: read `.agents/skills/<name>/SKILL.md`.

### Check the layout in `tests/agents.rs`

The check is a function that takes a root directory and returns a list of problems, so that each failure Scenario can be tested in a temporary directory. One more test applies it to the repository. It becomes part of `cargo test`, so `check.sh` and CI stay the same. The existing tests that look for rules in `CLAUDE.md` read `AGENTS.md` instead.

### Update the active change `enforce-conventional-commits`

Its `commit-convention` spec says that the commit rules are in `CLAUDE.md` and describes a Claude Code session. It is not archived yet, so its text is changed to `AGENTS.md` and any agent. Archived changes are history and stay as they are.

## Risks / Trade-offs

- [The skill links do not work on Windows without symlink support] → The seven OpenSpec links already have this limit. The shared files in `.agents/skills/` still work.
- [Some agents read both skill directories and could list a skill twice] → Both paths lead to the same file, so the instructions cannot differ.
- [The tests check the layout, not how each agent behaves] → Run Codex and Claude Code once during implementation. CI does not install agents.
