//! Checks that `feature_list.json` follows the harness rules and matches the OpenSpec state.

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
        return vec!["the features array is missing".into()];
    };
    let statuses: BTreeMap<&str, &str> = features
        .iter()
        .map(|feature| (text(feature, "id"), text(feature, "status")))
        .collect();

    let mut problems = Vec::new();
    if statuses.len() != features.len() {
        problems.push("duplicate feature ID".into());
    }
    if statuses.values().filter(|s| **s == "in-progress").count() > 1 {
        problems.push("only one feature can be in-progress".into());
    }

    let mut linked = BTreeSet::new();
    for feature in features {
        let (id, status) = (text(feature, "id"), text(feature, "status"));
        if id.is_empty() {
            problems.push("a feature has no ID".into());
        }
        if !STATUSES.contains(&status) {
            problems.push(format!("{id}: unknown status '{status}'"));
        }

        for dependency in feature["dependencies"].as_array().into_iter().flatten() {
            let dependency = dependency.as_str().unwrap_or_default();
            match statuses.get(dependency) {
                None => problems.push(format!("{id}: depends on missing feature '{dependency}'")),
                Some(&state) if state != "done" && ["in-progress", "done"].contains(&status) => {
                    problems.push(format!("{id}: dependency '{dependency}' is not done"));
                }
                Some(_) => {}
            }
        }

        if status == "done" && text(feature, "evidence").is_empty() {
            problems.push(format!("{id}: done but evidence is empty"));
        }

        let change = text(feature, "change");
        if change.is_empty() {
            continue;
        }
        if !linked.insert(change) {
            problems.push(format!(
                "{id}: change '{change}' is also linked to another feature"
            ));
        }
        if active.contains(change) {
            if status == "done" {
                problems.push(format!("{id}: done but change '{change}' is not archived"));
            }
        } else if !archived.contains(change) {
            problems.push(format!("{id}: OpenSpec change '{change}' does not exist"));
        }
    }

    for change in active {
        if !linked.contains(change.as_str()) {
            problems.push(format!("OpenSpec change '{change}' has no linked feature"));
        }
    }
    problems
}

fn directories(path: &Path) -> BTreeSet<String> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .map(|entry| entry.expect("directory entry should be readable"))
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn repository_state_follows_harness_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list = fs::read_to_string(root.join("feature_list.json"))
        .expect("feature_list.json should be readable");
    let list = serde_json::from_str(&list).expect("feature_list.json should be valid JSON");

    let changes = root.join("openspec/changes");
    let mut active = directories(&changes);
    active.remove("archive");
    // Archived changes are named `YYYY-MM-DD-<change-name>`.
    let archived = directories(&changes.join("archive"))
        .iter()
        .filter_map(|name| name.splitn(4, '-').nth(3).map(String::from))
        .collect();

    let problems = find_problems(&list, &active, &archived);
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// Assumes a repository with the active change `active` and the archived change `old`.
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
        {"id": "a", "status": "done", "change": "old", "evidence": "passed"},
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
            "only one",
        ),
        (
            json!([linked, {"id": "a", "status": "finished"}]),
            "unknown status",
        ),
        (json!([linked, {"status": "blocked"}]), "has no ID"),
        (
            json!([linked, {"id": "a", "status": "blocked"}, {"id": "a", "status": "blocked"}]),
            "duplicate",
        ),
        (
            json!([linked, {"id": "a", "status": "blocked", "dependencies": ["x"]}]),
            "missing feature",
        ),
        (
            json!([
                {"id": "z", "status": "in-progress", "change": "active", "dependencies": ["a"]},
                {"id": "a", "status": "not-started"},
            ]),
            "is not done",
        ),
        (json!([linked, {"id": "a", "status": "done"}]), "evidence"),
        (
            json!([linked, {"id": "a", "status": "blocked", "change": "x"}]),
            "'x' does not exist",
        ),
        (
            json!([linked, {"id": "a", "status": "blocked", "change": "active"}]),
            "another feature",
        ),
        (
            json!([{"id": "a", "status": "done", "change": "active", "evidence": "passed"}]),
            "not archived",
        ),
        (
            json!([{"id": "a", "status": "blocked"}]),
            "no linked feature",
        ),
    ];
    for (features, expected) in cases {
        let problems = problems_for(features);
        assert_eq!(problems.len(), 1, "{expected}: {problems:?}");
        assert!(problems[0].contains(expected), "{expected}: {problems:?}");
    }
}
