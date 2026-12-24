# rsi-agent

English | [한국어](README.ko.md)

An agent project whose long-term goal is recursive self-improvement (RSI). It is built up from the basics, one feature at a time. Each feature is agreed as a spec with [OpenSpec](https://github.com/Fission-AI/OpenSpec) before it is implemented. There are no agent features yet.

## Setup

You need Node.js 22.20 or later and [uv](https://docs.astral.sh/uv/).

```bash
./init.sh
```

This installs dependencies and runs every check. To run only the checks again, use `npm run check`.

## Workflow

Each feature maps to one OpenSpec change. In Claude Code:

1. Pick the next feature in `feature_list.json`. To think an idea through first, use `/openspec-explore`.
2. Run `/openspec-propose <what to build>` to create the proposal, specs, design, and task list.
3. Review and approve `openspec/changes/<change-name>/`.
4. Run `/openspec-apply-change` to implement the task list.
5. Run `/openspec-archive-change` to archive the change and update the main specs. Then mark the feature `done` and record the evidence.

Specs and agent instructions are written in Korean.

## Structure

| Path | Purpose |
| --- | --- |
| `CLAUDE.md` | Startup steps, working rules, and definition of done for the agent |
| `feature_list.json` | Feature order, status, linked OpenSpec change, and completion evidence |
| `progress.md` | Current state, decisions, risks, and session log |
| `session-handoff.md` | Handoff form for stopping partway through a feature |
| `init.sh` | Installation and all checks |
| `scripts/check_harness.py` | Fails when feature status and OpenSpec changes disagree |
| `openspec/specs/` | Main specs for the current system |
| `openspec/changes/` | Active and archived changes |
| `openspec/config.yaml` | Spec language, writing rules, and harness update guidance |
| `.claude/skills/` | OpenSpec skills (symlinks to `.agents/skills/`) and `harness-creator` |
| `src/rsi_agent/`, `tests/` | Python package and tests |

`harness-creator` comes from [walkinglabs/learn-harness-engineering](https://github.com/walkinglabs/learn-harness-engineering) (MIT). Its source commit is recorded in `skills-lock.json`. Run `npm run harness:audit` to audit the harness setup.

To upgrade OpenSpec, change its version in `package.json`, then run `npm install && npx openspec update`.
