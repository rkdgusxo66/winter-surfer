"""feature_list.json이 하네스 규칙과 OpenSpec 상태에 맞는지 검사한다."""

import json
import re
import sys
from pathlib import Path
from typing import Any

STATUSES = {"not-started", "in-progress", "blocked", "done"}


def _directories(path: Path) -> set[str]:
    return {entry.name for entry in path.iterdir() if entry.is_dir()} if path.is_dir() else set()


def find_problems(root: Path) -> list[str]:
    try:
        data: Any = json.loads((root / "feature_list.json").read_text(encoding="utf-8"))
        features: list[dict[str, Any]] = data["features"]
        by_id = {feature["id"]: feature for feature in features}
        statuses = {feature["id"]: feature["status"] for feature in features}
    except (OSError, ValueError, KeyError, TypeError) as error:
        return [f"feature_list.json을 읽을 수 없다: {error!r}"]

    changes = root / "openspec" / "changes"
    active = _directories(changes) - {"archive"}
    archived = {
        re.sub(r"^\d{4}-\d{2}-\d{2}-", "", name) for name in _directories(changes / "archive")
    }

    problems: list[str] = []
    if len(by_id) != len(features):
        problems.append("중복된 기능 ID가 있다")

    in_progress = [feature_id for feature_id, status in statuses.items() if status == "in-progress"]
    if len(in_progress) > 1:
        problems.append(f"in-progress 기능은 하나만 둘 수 있다: {', '.join(in_progress)}")

    linked: set[str] = set()
    for feature_id, feature in by_id.items():
        status = statuses[feature_id]
        change = feature.get("change")
        if status not in STATUSES:
            problems.append(f"{feature_id}: 알 수 없는 상태 '{status}'")

        for dependency in feature.get("dependencies", []):
            if dependency not in by_id:
                problems.append(f"{feature_id}: 없는 기능 '{dependency}'에 의존한다")
            elif status in {"in-progress", "done"} and statuses[dependency] != "done":
                problems.append(f"{feature_id}: 선행 기능 '{dependency}'이 끝나지 않았다")

        if status == "done" and not str(feature.get("evidence") or "").strip():
            problems.append(f"{feature_id}: done이지만 evidence가 비어 있다")

        if change:
            if change in linked:
                problems.append(f"{feature_id}: 변경 '{change}'이 다른 기능에도 연결되어 있다")
            linked.add(change)
            if change not in active | archived:
                problems.append(f"{feature_id}: OpenSpec 변경 '{change}'이 없다")
            elif status == "done" and change in active:
                problems.append(f"{feature_id}: done이지만 변경 '{change}'이 보관되지 않았다")

    problems.extend(
        f"OpenSpec 변경 '{change}'에 연결된 기능이 없다" for change in sorted(active - linked)
    )
    return problems


def main() -> int:
    problems = find_problems(Path(__file__).resolve().parent.parent)
    for problem in problems:
        print(f"✗ {problem}", file=sys.stderr)
    if not problems:
        print("✓ 하네스 상태가 올바르다")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
