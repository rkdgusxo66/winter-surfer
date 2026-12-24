# Design

## Context

See `proposal.md` for the motivation and scope. Three things constrain the translation:

- Tests compare some text exactly, such as the harness problem messages in `tests/harness.rs`.
- The spec of `enforce-conventional-commits` has not been archived, so its delta becomes a main spec later.
- `feat-003` is still `in-progress` because the `main` ruleset is not enabled. The harness allows only one feature in progress.

## Goals / Non-Goals

**Goals:**

- Keep the meaning, structure, and test coverage of every translated file.

**Non-Goals:**

- Improving or reorganizing the content while translating it.

## Decisions

### Mark `feat-003` as `blocked` while this feature is in progress

Its remaining work waits for the user to enable the ruleset on GitHub. `blocked` describes that state, and the harness check accepts it with an active change. `feat-003` returns to `in-progress` once the ruleset is on. Finishing `feat-003` first was the alternative, but it would hold the translation until the ruleset is enabled.

### Translate specs in place

A delta that renames every requirement and scenario would present a wording change as a behavior change. The main spec and the active delta are edited directly instead, and `openspec validate --all --strict` checks their structure.

### Translate the archived change too

The request covers all Korean content, and the archive is part of the public repository. Only the wording changes. Dates, results, and task status stay as they were.

### Keep non-ASCII coverage in the commit tests

The commit message spec does not restrict the language of a description, and the Korean test messages covered that. One accented example, `feat: add café menu`, replaces them. All other examples become plain English.

## Risks / Trade-offs

- [A translation changes the meaning of a rule] → Compare each file with the original in the diff, and keep headings, lists, and checkboxes in the same order.
- [A test passes only because its data changed] → Keep the number of tests and cases the same.
- [Saved diffs for the `feat-003` follow-up no longer apply] → Reapply that small diff by hand when `feat-003` resumes.
