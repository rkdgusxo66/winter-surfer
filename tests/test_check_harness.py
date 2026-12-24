import json
from pathlib import Path
from typing import Any

import pytest
from check_harness import find_problems


def feature(feature_id: str = "feat-001", **overrides: Any) -> dict[str, Any]:
    return {"id": feature_id, "status": "not-started", **overrides}


def write_project(root: Path, *features: dict[str, Any]) -> None:
    (root / "openspec/changes/active-change").mkdir(parents=True)
    (root / "openspec/changes/archive/2026-01-02-old-change").mkdir(parents=True)
    (root / "feature_list.json").write_text(json.dumps({"features": features}), encoding="utf-8")


LINKED = feature("feat-900", status="in-progress", change="active-change")


def test_valid_project_has_no_problems(tmp_path: Path) -> None:
    done = feature(status="done", change="old-change", evidence="npm run check 통과")
    write_project(tmp_path, done, {**LINKED, "dependencies": ["feat-001"]})
    assert find_problems(tmp_path) == []


@pytest.mark.parametrize(
    ("features", "expected"),
    [
        ([LINKED, feature(status="in-progress")], "하나만"),
        ([LINKED, feature(status="finished")], "알 수 없는 상태"),
        ([LINKED, feature(), feature()], "중복된"),
        ([LINKED, feature(dependencies=["feat-404"])], "없는 기능"),
        ([{**LINKED, "dependencies": ["feat-001"]}, feature()], "끝나지 않았다"),
        ([LINKED, feature(status="done")], "evidence"),
        ([LINKED, feature(change="missing")], "'missing'이 없다"),
        ([LINKED, feature(change="active-change")], "다른 기능에도"),
        ([feature(status="done", change="active-change", evidence="통과")], "보관되지"),
        ([feature()], "연결된 기능이 없다"),
    ],
)
def test_rule_violations_are_reported(
    tmp_path: Path, features: list[dict[str, Any]], expected: str
) -> None:
    write_project(tmp_path, *features)
    problems = find_problems(tmp_path)
    assert len(problems) == 1
    assert expected in problems[0]


def test_unreadable_feature_list_is_reported(tmp_path: Path) -> None:
    (tmp_path / "feature_list.json").write_text("{", encoding="utf-8")
    assert "읽을 수 없다" in find_problems(tmp_path)[0]
