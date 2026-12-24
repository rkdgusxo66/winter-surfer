//! Checks the full check that CI runs and the GitHub Actions configuration.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const CHECKS: [&str; 5] = [
    "openspec validate",
    "cargo fmt",
    "cargo clippy",
    "cargo build",
    "cargo test",
];

/// A fake command that prints its name and first argument, and fails if they equal `FAIL`.
const STUB: &str = r#"#!/bin/bash
call="${0##*/} $1"
echo "$call"
[ "$call" != "$FAIL" ]
"#;

/// Runs `check.sh` with fake tools and returns whether it passed and which checks were called.
fn run_check(stubs: &Path, fail: &str) -> (bool, Vec<String>) {
    let path = format!("{}:{}", stubs.display(), std::env::var("PATH").unwrap());
    let output = Command::new(Path::new(ROOT).join("scripts/check.sh"))
        .env("PATH", path)
        .env("FAIL", fail)
        .output()
        .expect("check.sh should be executable");
    let calls = String::from_utf8(output.stdout).unwrap();
    (
        output.status.success(),
        calls.lines().map(String::from).collect(),
    )
}

#[test]
fn full_check_runs_every_check_and_stops_on_failure() {
    let stubs = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stubs");
    fs::create_dir_all(&stubs).unwrap();
    for tool in ["openspec", "cargo"] {
        let path = stubs.join(tool);
        fs::write(&path, STUB).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let (passed, calls) = run_check(&stubs, "");
    assert!(passed);
    assert_eq!(calls, CHECKS);

    for (index, check) in CHECKS.iter().enumerate() {
        let (passed, calls) = run_check(&stubs, check);
        assert!(!passed, "a failure of {check} should fail the full check");
        assert_eq!(calls, CHECKS[..=index]);
    }
}

#[test]
fn workflow_matches_spec() {
    let workflow = fs::read_to_string(Path::new(ROOT).join(".github/workflows/ci.yml"))
        .expect("ci.yml should be readable");
    let expected = [
        (
            "triggers",
            "\non:\n  push:\n    branches: [main]\n  pull_request:\n",
        ),
        ("read permission", "\npermissions:\n  contents: read\n\n"),
        ("full check", "run: ./scripts/check.sh\n"),
        (
            "version lookup",
            r#"version="$(sed -n 's/^OPENSPEC_REQUIRED="\(.*\)"$/\1/p' init.sh)""#,
        ),
        ("version selection", r#"OPENSPEC_VERSION="v$version" sh"#),
        ("version comparison", r#"[ "$installed" = "$version" ]"#),
    ];
    for (name, text) in expected {
        assert!(
            workflow.contains(text),
            "{name}: {text:?} is missing from ci.yml"
        );
    }
    assert_eq!(workflow.matches("permissions:").count(), 1);
    assert!(!workflow.contains("secrets."));
}
