//! `feature_list.json`이 하네스 규칙과 OpenSpec 상태에 맞는지 검사한다.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

const STATUSES: [&str; 4] = ["not-started", "in-progress", "blocked", "done"];

fn text<'a>(feature: &'a Value, key: &str) -> &'a str {
    feature[key].as_str().unwrap_or_default().trim()
}

fn find_problems(
    list: &Value,
    active: &BTreeSet<String>,
    archived: &BTreeSet<String>,
) -> Vec<String> {
    let Some(features) = list["features"].as_array() else {
        return vec!["features 배열이 없다".into()];
    };
    let statuses: BTreeMap<&str, &str> = features
        .iter()
        .map(|feature| (text(feature, "id"), text(feature, "status")))
        .collect();

    let mut problems = Vec::new();
    if statuses.len() != features.len() {
        problems.push("중복된 기능 ID가 있다".into());
    }
    if statuses.values().filter(|s| **s == "in-progress").count() > 1 {
        problems.push("in-progress 기능은 하나만 둘 수 있다".into());
    }

    let mut linked = BTreeSet::new();
    for feature in features {
        let (id, status) = (text(feature, "id"), text(feature, "status"));
        if id.is_empty() {
            problems.push("ID가 없는 기능이 있다".into());
        }
        if !STATUSES.contains(&status) {
            problems.push(format!("{id}: 알 수 없는 상태 '{status}'"));
        }

        for dependency in feature["dependencies"].as_array().into_iter().flatten() {
            let dependency = dependency.as_str().unwrap_or_default();
            match statuses.get(dependency) {
                None => problems.push(format!("{id}: 없는 기능 '{dependency}'에 의존한다")),
                Some(&state) if state != "done" && ["in-progress", "done"].contains(&status) => {
                    problems.push(format!("{id}: 선행 기능 '{dependency}'이 끝나지 않았다"));
                }
                Some(_) => {}
            }
        }

        if status == "done" && text(feature, "evidence").is_empty() {
            problems.push(format!("{id}: done이지만 evidence가 비어 있다"));
        }

        let change = text(feature, "change");
        if change.is_empty() {
            continue;
        }
        if !linked.insert(change) {
            problems.push(format!(
                "{id}: 변경 '{change}'이 다른 기능에도 연결되어 있다"
            ));
        }
        if active.contains(change) {
            if status == "done" {
                problems.push(format!(
                    "{id}: done이지만 변경 '{change}'이 보관되지 않았다"
                ));
            }
        } else if !archived.contains(change) {
            problems.push(format!("{id}: OpenSpec 변경 '{change}'이 없다"));
        }
    }

    for change in active {
        if !linked.contains(change.as_str()) {
            problems.push(format!("OpenSpec 변경 '{change}'에 연결된 기능이 없다"));
        }
    }
    problems
}

fn directories(path: &Path) -> BTreeSet<String> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .map(|entry| entry.expect("디렉터리 항목을 읽을 수 있어야 한다"))
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn repository_state_follows_harness_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list = fs::read_to_string(root.join("feature_list.json"))
        .expect("feature_list.json을 읽을 수 있어야 한다");
    let list = serde_json::from_str(&list).expect("feature_list.json은 올바른 JSON이어야 한다");

    let changes = root.join("openspec/changes");
    let mut active = directories(&changes);
    active.remove("archive");
    // 보관된 변경의 이름은 `YYYY-MM-DD-<변경 이름>`이다.
    let archived = directories(&changes.join("archive"))
        .iter()
        .filter_map(|name| name.splitn(4, '-').nth(3).map(String::from))
        .collect();

    let problems = find_problems(&list, &active, &archived);
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// 진행 중인 변경 `active`와 보관된 변경 `old`가 있는 저장소를 가정한다.
fn problems_for(features: Value) -> Vec<String> {
    find_problems(
        &json!({ "features": features }),
        &BTreeSet::from(["active".into()]),
        &BTreeSet::from(["old".into()]),
    )
}

#[test]
fn valid_features_have_no_problems() {
    let problems = problems_for(json!([
        {"id": "a", "status": "done", "change": "old", "evidence": "통과"},
        {"id": "b", "status": "in-progress", "change": "active", "dependencies": ["a"]},
    ]));
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn rule_violations_are_reported() {
    let linked = json!({"id": "z", "status": "in-progress", "change": "active"});
    let cases = [
        (
            json!([linked, {"id": "a", "status": "in-progress"}]),
            "하나만",
        ),
        (
            json!([linked, {"id": "a", "status": "finished"}]),
            "알 수 없는 상태",
        ),
        (json!([linked, {"status": "blocked"}]), "ID가 없는"),
        (
            json!([linked, {"id": "a", "status": "blocked"}, {"id": "a", "status": "blocked"}]),
            "중복된",
        ),
        (
            json!([linked, {"id": "a", "status": "blocked", "dependencies": ["x"]}]),
            "없는 기능",
        ),
        (
            json!([
                {"id": "z", "status": "in-progress", "change": "active", "dependencies": ["a"]},
                {"id": "a", "status": "not-started"},
            ]),
            "끝나지 않았다",
        ),
        (json!([linked, {"id": "a", "status": "done"}]), "evidence"),
        (
            json!([linked, {"id": "a", "status": "blocked", "change": "x"}]),
            "'x'이 없다",
        ),
        (
            json!([linked, {"id": "a", "status": "blocked", "change": "active"}]),
            "다른 기능에도",
        ),
        (
            json!([{"id": "a", "status": "done", "change": "active", "evidence": "통과"}]),
            "보관되지",
        ),
        (
            json!([{"id": "a", "status": "blocked"}]),
            "연결된 기능이 없다",
        ),
    ];
    for (features, expected) in cases {
        let problems = problems_for(features);
        assert_eq!(problems.len(), 1, "{expected}: {problems:?}");
        assert!(problems[0].contains(expected), "{expected}: {problems:?}");
    }
}
