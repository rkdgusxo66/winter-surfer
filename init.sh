#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"

OPENSPEC_REQUIRED="2.4.2"

if ! command -v cargo >/dev/null; then
  echo "Rust가 없습니다. https://rustup.rs 에서 설치하세요." >&2
  exit 1
fi

if ! command -v openspec >/dev/null; then
  echo "OpenSpec이 없습니다. 아래 명령으로 설치하세요 (Node.js 불필요)." >&2
  echo "  curl -fsSL https://openspec.dev/cli/install.sh | OPENSPEC_VERSION=v$OPENSPEC_REQUIRED sh" >&2
  exit 1
fi

installed="$(openspec --version)"
if [ "$installed" != "$OPENSPEC_REQUIRED" ]; then
  echo "주의: OpenSpec $installed 이(가) 설치되어 있습니다. 이 저장소는 $OPENSPEC_REQUIRED 기준입니다." >&2
fi

echo "=== 전체 검사 (spec, format, lint, build, test) ==="
./scripts/check.sh

echo "=== 준비 완료 ==="
echo "다음: feature_list.json과 progress.md를 읽고 기능 하나를 고르세요."
