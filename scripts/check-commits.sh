#!/bin/bash
# Checks that every commit message in a PR, and the PR title, follows Conventional Commits.
# Checks the commits between BASE_SHA and HEAD_SHA, and PR_TITLE. Requires cocogitto (cog).
set -uo pipefail

: "${BASE_SHA:?}" "${HEAD_SHA:?}" "${PR_TITLE:?}"
status=0

echo "=== Commit messages ==="
cog check "$BASE_SHA..$HEAD_SHA" || status=1

echo "=== PR title ==="
# Inside a repository, cog verify needs a Git user name, which CI does not have. Run it outside.
printf '%s\n' "$PR_TITLE" | (cd / && cog verify --file -) || status=1

exit "$status"
