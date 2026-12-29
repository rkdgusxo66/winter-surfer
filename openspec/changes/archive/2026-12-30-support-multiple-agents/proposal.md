# Proposal

## Why

The harness rules and two of the nine skills are stored only where Claude Code looks for them. Another agent, such as Codex, opens the repository without the rules, so it can skip the spec approval step or miss the definition of done. Keep the rules and skills in the shared locations that many agents read, so that the same harness applies whichever agent does the work.

## What Changes

- The rules move from `CLAUDE.md` to `AGENTS.md`, with the same meaning. `CLAUDE.md` stays as one line that imports `AGENTS.md`, so Claude Code reads the same rules.
- The `git-commit` and `harness-creator` skills move from `.claude/skills/` to `.agents/skills/`, where the OpenSpec skills already are. `.claude/skills/` keeps a link to each skill.
- `AGENTS.md` tells agents that do not load skills by themselves where to find them.
- `AGENTS.md` and both READMEs name the workflow skills, such as `openspec-propose`, instead of Claude Code's slash commands, because each agent starts a skill in a different way.
- The full check fails if the rules or skills are split between agents again.

Out of scope for this change:

- Changes to the rules, the workflow, or the content of the skills
- Settings for one specific agent, such as command permissions. `.claude/settings.json` stays as it is.
- Agents that read neither `AGENTS.md` nor `CLAUDE.md` by default, such as Gemini CLI, which needs its own settings file
- Several agents working at the same time
- The agent program that this repository will build

## Capabilities

### New Capabilities

- `agent-compatibility`: Gives every coding agent that works on the repository the same rules and skills.

### Modified Capabilities

None. `commit-convention` also names `CLAUDE.md`, but it is still part of the active change `enforce-conventional-commits`, so that change is edited directly.

## Impact

- New files: `AGENTS.md`, `tests/agents.rs`
- Moved: `.claude/skills/git-commit/`, `.claude/skills/harness-creator/`
- Modified: `CLAUDE.md`, `README.md`, `README.ko.md`, `tests/commits.rs`, `tests/comments.rs`, and the `commit-convention` spec in `openspec/changes/enforce-conventional-commits/`
- The Rust program, its dependencies, and the CI workflows do not change.
