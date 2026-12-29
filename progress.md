# Progress

## Current State

- **Last Updated:** 2026-12-30
- **Feature in progress:** none. `feat-003` is `blocked`.
- **Next:** Once the user enables the `main` ruleset, resume `feat-003` at task 3.2 of `enforce-conventional-commits`.

## Blockers / Risks

- `feat-003` is `blocked` until the user enables the `main` ruleset on GitHub.
- The agent structure and the model to use have not been decided.

## Decisions

- The implementation language is Rust. npm and Python are not used, and OpenSpec runs as a standalone executable that does not need Node.js.
- Self-improvement is the final goal. Basic features are built step by step, and the user adds features one at a time.
- Rules live only in `AGENTS.md` and skills only in `.agents/skills/`. `CLAUDE.md` imports the rules, and `.claude/skills/` links to the skills.
- One feature maps to one OpenSpec change. Detailed tasks are written only in OpenSpec's `tasks.md` and are not repeated in `feature_list.json`.

## Session Log

### 2026-12-30

- Registered the harness for any coding agent as `feat-006` and proposed the OpenSpec change `support-multiple-agents`. After approval, moved the rules to `AGENTS.md` and all skills to `.agents/skills/`, added the layout check in `tests/agents.rs`, and archived the change.

### 2026-12-25

- Registered the comment ban as `feat-005` and proposed the OpenSpec change `forbid-comments`. After approval, added the check in `tests/comments.rs`, removed the existing comments from the Rust code, documented the rule, and archived the change.

### 2026-12-24

- Set up the OpenSpec environment and added the harness with the `harness-creator` skill.
- Replaced the provisional Python and npm setup with Rust.
- Registered CI as `feat-002` and proposed the OpenSpec change `add-ci`. Implemented it after approval, confirmed that CI passed on PR 1, and archived the change.
- Registered Conventional Commits enforcement as `feat-003` and proposed the OpenSpec change `enforce-conventional-commits`. After approval, implemented the commit check, the skill, and the documentation.
- Registered the translation of the remaining Korean content as `feat-004` and proposed the OpenSpec change `translate-repository-to-english`. After approval, marked `feat-003` as `blocked`, translated the content, and archived the change.
