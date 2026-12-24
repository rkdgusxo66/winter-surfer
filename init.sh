#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"

OPENSPEC_REQUIRED="2.4.2"

if ! command -v cargo >/dev/null; then
  echo "Rust is not installed. Install it from https://rustup.rs." >&2
  exit 1
fi

if ! command -v openspec >/dev/null; then
  echo "OpenSpec is not installed. Install it with the command below (Node.js is not needed)." >&2
  echo "  curl -fsSL https://openspec.dev/cli/install.sh | OPENSPEC_VERSION=v$OPENSPEC_REQUIRED sh" >&2
  exit 1
fi

installed="$(openspec --version)"
if [ "$installed" != "$OPENSPEC_REQUIRED" ]; then
  echo "Warning: OpenSpec $installed is installed. This repository expects $OPENSPEC_REQUIRED." >&2
fi

echo "=== Full check (spec, format, lint, build, test) ==="
./scripts/check.sh

echo "=== Ready ==="
echo "Next: read feature_list.json and progress.md, then pick one feature."
