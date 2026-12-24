# continuous-integration Specification

## Purpose

Automatically verify on GitHub that code pushed to the repository passes the full project check, and show the result on commits and PRs so that broken code is found early.

## Requirements

### Requirement: Check code automatically when it is pushed
CI SHALL run without human action on every push to the `main` branch and whenever a PR is created or updated.

#### Scenario: Push to main
- **WHEN** a commit is pushed to the `main` branch
- **THEN** CI runs for that commit

#### Scenario: PR creation and update
- **WHEN** a PR is created or a commit is added to a PR branch
- **THEN** CI runs for that PR

### Requirement: Run the same full check as local development
CI SHALL run `./scripts/check.sh`, the same command as the local full check. The full check MUST include spec validation, format check, lint, build, and tests.

#### Scenario: All checks pass
- **WHEN** all five checks succeed
- **THEN** the full check ends in success

#### Scenario: One check fails
- **WHEN** any of the five checks fails
- **THEN** the full check ends in failure
- **AND** the CI result is shown as failed

### Requirement: Use the OpenSpec version set by the repository
CI SHALL validate specs with the OpenSpec version written in `init.sh`.

#### Scenario: Version matches
- **WHEN** CI installs OpenSpec
- **THEN** the installed version is the same as the version written in `init.sh`

#### Scenario: Version does not match
- **WHEN** the installed version differs from the version written in `init.sh`
- **THEN** CI fails

### Requirement: Use read permission only
CI SHALL run with only the permission to read repository contents, and does not require secrets or any permission to change the repository.

#### Scenario: Restricted permissions
- **WHEN** CI runs
- **THEN** the only repository permission granted is reading contents
