#!/bin/bash
# PR의 모든 커밋 메시지와 PR 제목이 Conventional Commits 형식인지 확인한다.
# BASE_SHA와 HEAD_SHA 사이의 커밋과 PR_TITLE을 검사한다. cocogitto(cog)가 필요하다.
set -uo pipefail

: "${BASE_SHA:?}" "${HEAD_SHA:?}" "${PR_TITLE:?}"
status=0

echo "=== 커밋 메시지 ==="
cog check "$BASE_SHA..$HEAD_SHA" || status=1

echo "=== PR 제목 ==="
# Inside a repository, cog verify needs a Git user name, which CI does not have. Run it outside.
printf '%s\n' "$PR_TITLE" | (cd / && cog verify --file -) || status=1

exit "$status"
