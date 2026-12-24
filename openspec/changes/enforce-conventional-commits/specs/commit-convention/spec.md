# Spec Delta

## Purpose

Make new commit messages and PR titles follow the Conventional Commits format, so that the type and impact of a change are clear from the commit history alone.

## ADDED Requirements

### Requirement: Check the commit message format
The check SHALL pass only when the first line of the message has the format `<type>: <description>` or `<type>(<scope>): <description>`. A `!` before the colon marks a breaking change and MUST be allowed. The language of the description is not restricted.

#### Scenario: Valid format
- **WHEN** the message is one of `feat: add terminal chat`, `fix(ci): correct version check`, or `feat!: change config format`
- **THEN** the check passes

#### Scenario: Missing type
- **WHEN** the message is `Add CI`
- **THEN** the check fails

#### Scenario: No space after the colon
- **WHEN** the message is `feat:add chat`
- **THEN** the check fails

### Requirement: Allow only the listed types
The check SHALL allow only the types `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, and `revert`.

#### Scenario: Allowed type
- **WHEN** the message has a valid format and starts with one of the 11 types above
- **THEN** the check passes

#### Scenario: Type not in the list
- **WHEN** the message is `feature: add chat`
- **THEN** the check fails

### Requirement: Check every commit in a PR
When a PR is created or updated, CI SHALL check the message of every commit that the PR adds to `main`. Commits already in `main` MUST NOT be checked.

#### Scenario: A middle commit is invalid
- **WHEN** only the second of three commits does not follow the format
- **THEN** the check fails
- **AND** the invalid commit and the reason are printed

#### Scenario: Old commits are excluded
- **WHEN** `main` has commits that do not follow the format and every commit in the PR follows it
- **THEN** the commit check passes

#### Scenario: Merge commit
- **WHEN** the PR branch has a `Merge branch 'main' into x` commit
- **THEN** the check fails

### Requirement: Check the PR title
CI SHALL check the PR title against the same format as commit messages when a PR is created or updated and when its title is edited. The title MUST be treated literally and not interpreted as a command.

#### Scenario: Invalid title
- **WHEN** every commit follows the format but the PR title is `Add CI`
- **THEN** the check fails

#### Scenario: Title is corrected
- **WHEN** an invalid PR title is changed to a valid format
- **THEN** the check runs again without a new commit and passes

#### Scenario: Title contains shell syntax
- **WHEN** the PR title is `feat: add $(touch file)`
- **THEN** the command inside the title is not executed

### Requirement: Document the commit rules in the repository
The repository SHALL document the commit message format and the allowed types in `CLAUDE.md` and both READMEs, and provide a skill for creating commits together with its source and license.

#### Scenario: Commit in a new session
- **WHEN** a new Claude Code session opens the repository
- **THEN** the commit message format can be found in `CLAUDE.md`
- **AND** the `git-commit` skill can be used
