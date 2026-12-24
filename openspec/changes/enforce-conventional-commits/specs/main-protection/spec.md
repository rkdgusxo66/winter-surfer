# Spec Delta

## Purpose

Keep changes that have not been checked out of `main`, so that the code and commit history in `main` always meet the project rules.

## ADDED Requirements

### Requirement: Change main only through PRs
The repository SHALL reject direct pushes to `main`, force pushes to it, and its deletion. This rule MUST also apply to repository administrators.

#### Scenario: Direct push
- **WHEN** an administrator pushes a commit to `main` without a PR
- **THEN** GitHub rejects the push

#### Scenario: Rule inspection
- **WHEN** the rules applied to `main` are queried through the GitHub API
- **THEN** the rules that require a PR, block force pushes, and block deletion are enabled
- **AND** no user can bypass them

### Requirement: Require passing checks before merging
The repository SHALL allow merging only PRs that pass both the full check and the commit message check.

#### Scenario: Check fails
- **WHEN** either of the two checks has failed or has not finished
- **THEN** the PR cannot be merged

#### Scenario: Checks pass
- **WHEN** both checks have passed
- **THEN** the PR can be merged without approval from another person

### Requirement: Do not create merge commits
The repository SHALL allow only squash or rebase merges into `main`.

#### Scenario: Merge method
- **WHEN** someone tries to merge a PR with a merge commit
- **THEN** GitHub rejects the merge
