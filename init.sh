#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"

echo "=== 의존성 설치 ==="
npm ci
uv sync --locked

echo "=== 전체 검사 (spec, harness, lint, type, test) ==="
npm run check

echo "=== 준비 완료 ==="
echo "다음: feature_list.json과 progress.md를 읽고 기능 하나를 고르세요."
