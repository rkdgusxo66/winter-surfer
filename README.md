# winter-surfer

English | [Korean](README.ko.md)

An agent project written in Rust. It is built up from the basics, one feature at a time. Each feature is agreed as a spec with [OpenSpec](https://github.com/Fission-AI/OpenSpec) before it is implemented. There are no agent features yet.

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

Each feature maps to one OpenSpec change. The steps below use skills from `.agents/skills/`. Ask your coding agent to use each one by name:

1. Pick the next feature in `feature_list.json`. To think an idea through first, use `openspec-explore`.
2. Use `openspec-propose` and say what to build. It creates the proposal, specs, design, and task list.
3. Review and approve `openspec/changes/<change-name>/`.
4. Use `openspec-apply-change` to implement the task list.
5. Use `openspec-archive-change` to archive the change and update the main specs. Then mark the feature `done` and record the evidence.

New documents, specs, code comments, commit messages, and pull requests are written in English.
