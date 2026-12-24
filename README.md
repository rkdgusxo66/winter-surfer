# rsi-agent

English | [한국어](README.ko.md)

An agent project whose long-term goal is recursive self-improvement (RSI). It is built up from the basics, one feature at a time. Each feature is agreed as a spec with [OpenSpec](https://github.com/Fission-AI/OpenSpec) before it is implemented. There are no agent features yet.

## Setup

You need [Rust](https://rustup.rs) and OpenSpec 2.4.2. The standalone OpenSpec build does not need Node.js or npm:

```bash
curl -fsSL https://openspec.dev/cli/install.sh | OPENSPEC_VERSION=v2.4.2 sh
```

Then run:

```bash
./init.sh
```

This confirms that the required tools are installed and runs every check. To run only the checks again, use `./scripts/check.sh`. GitHub Actions runs the same `./scripts/check.sh` on every push to `main` and on every pull request.

## Workflow

Each feature maps to one OpenSpec change. In Claude Code:

1. Pick the next feature in `feature_list.json`. To think an idea through first, use `/openspec-explore`.
2. Run `/openspec-propose <what to build>` to create the proposal, specs, design, and task list.
3. Review and approve `openspec/changes/<change-name>/`.
4. Run `/openspec-apply-change` to implement the task list.
5. Run `/openspec-archive-change` to archive the change and update the main specs. Then mark the feature `done` and record the evidence.

New documents, specs, code comments, commit messages, and pull requests are written in English. Some earlier files are still in Korean.

## Commits and pull requests

Nobody can push directly to `main`. Open a pull request, let CI pass, then squash or rebase it. No approval from another person is needed.

CI checks that every commit message in the pull request, and the pull request title, follows [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```text
feat: add terminal chat
fix(ci): correct version check
```

The allowed types are `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`. Merge commits fail the check, so update a branch by rebasing it. In Claude Code, the `git-commit` skill can create the commits.

## Structure

| Path | Purpose |
| --- | --- |
| `CLAUDE.md` | Startup steps, working rules, and definition of done for the agent |
| `feature_list.json` | Feature order, status, linked OpenSpec change, and completion evidence |
| `progress.md` | Current state, decisions, risks, and session log |
| `session-handoff.md` | Handoff form for stopping partway through a feature |
| `init.sh` | Tool check and all checks |
| `scripts/check.sh` | Spec validation, rustfmt, clippy, build, and tests |
| `.github/workflows/ci.yml` | CI that runs the full check on pushes to `main` and on pull requests |
| `.github/workflows/commits.yml` | CI that checks the commit messages and title of a pull request |
| `scripts/check-commits.sh` | The commit message and title check that CI runs |
| `tests/harness.rs` | Fails when feature status and OpenSpec changes disagree |
| `openspec/specs/` | Main specs for the current system |
| `openspec/changes/` | Active and archived changes |
| `openspec/config.yaml` | Spec language, writing rules, and harness update guidance |
| `.claude/skills/` | OpenSpec skills (symlinks to `.agents/skills/`), `harness-creator`, and `git-commit` |
| `src/`, `tests/` | Rust program and tests |

`harness-creator` comes from [walkinglabs/learn-harness-engineering](https://github.com/walkinglabs/learn-harness-engineering) (MIT), and `git-commit` comes from [github/awesome-copilot](https://github.com/github/awesome-copilot) (MIT). Their source commits are recorded in `skills-lock.json`. The `harness-creator` scripts need Node.js, but nothing in the workflow above depends on them.

To upgrade OpenSpec, run `openspec install` and `openspec update`, then change the version in `init.sh` and both READMEs.
