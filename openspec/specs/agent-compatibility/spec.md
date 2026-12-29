# agent-compatibility Specification

## Purpose

Give every coding agent that works on this repository the same rules and skills, so that the harness does not depend on one vendor's tool.

## Requirements

### Requirement: Keep the rules in one shared file
The repository SHALL keep its agent rules in `AGENTS.md` at the root. `CLAUDE.md` MUST contain only an import of `AGENTS.md`, so that no rule exists in just one of them.

#### Scenario: Agent that reads AGENTS.md
- **WHEN** an agent that reads `AGENTS.md` opens the repository
- **THEN** it finds the startup workflow, the working rules, the commit rules, and the definition of done in that file

#### Scenario: Claude Code
- **WHEN** Claude Code opens the repository and reads `CLAUDE.md`
- **THEN** the import gives it the content of `AGENTS.md`

#### Scenario: Rule added to the wrong file
- **WHEN** `CLAUDE.md` contains anything other than the import
- **THEN** the full check fails

### Requirement: Keep the skills in one shared directory
The repository SHALL store every skill in `.agents/skills/`. `.claude/skills/` MUST contain exactly one link for each of those skills and no copies.

#### Scenario: Skill is available to every agent
- **WHEN** a skill is stored in `.agents/skills/` and linked from `.claude/skills/`
- **THEN** the full check passes
- **AND** both paths give the same `SKILL.md`

#### Scenario: Skill stored only for Claude Code
- **WHEN** `.claude/skills/` contains a skill that is not a link to the skill of the same name in `.agents/skills/`
- **THEN** the full check fails and names the skill

#### Scenario: Missing link
- **WHEN** a skill in `.agents/skills/` has no link in `.claude/skills/`
- **THEN** the full check fails and names the skill

### Requirement: Describe the workflow without agent-specific commands
`AGENTS.md`, `README.md`, and `README.ko.md` SHALL refer to the workflow skills by name and MUST NOT require the command syntax of one agent. `AGENTS.md` SHALL say where the skills are stored.

#### Scenario: Slash command in a document
- **WHEN** one of the three documents contains `/openspec-propose`
- **THEN** the full check fails and names the document

#### Scenario: Agent does not load skills by itself
- **WHEN** an agent reads only `AGENTS.md`
- **THEN** it finds the instruction to read `.agents/skills/<name>/SKILL.md` for the skill that a step names
