//! CI가 실행하는 전체 검사와 GitHub Actions 설정을 확인한다.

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

/// 호출된 이름과 첫 인자를 출력하고, `FAIL`과 같으면 실패하는 가짜 명령.
const STUB: &str = r#"#!/bin/bash
call="${0##*/} $1"
echo "$call"
[ "$call" != "$FAIL" ]
"#;

/// 가짜 도구로 `check.sh`를 실행하고, 성공 여부와 호출된 검사를 돌려준다.
fn run_check(stubs: &Path, fail: &str) -> (bool, Vec<String>) {
    let path = format!("{}:{}", stubs.display(), std::env::var("PATH").unwrap());
    let output = Command::new(Path::new(ROOT).join("scripts/check.sh"))
        .env("PATH", path)
        .env("FAIL", fail)
        .output()
        .expect("check.sh를 실행할 수 있어야 한다");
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
        assert!(!passed, "{check} 실패가 전체 실패로 이어져야 한다");
        assert_eq!(calls, CHECKS[..=index]);
    }
}

#[test]
fn workflow_matches_spec() {
    let workflow = fs::read_to_string(Path::new(ROOT).join(".github/workflows/ci.yml"))
        .expect("ci.yml을 읽을 수 있어야 한다");
    let expected = [
        (
            "실행 조건",
            "\non:\n  push:\n    branches: [main]\n  pull_request:\n",
        ),
        ("읽기 권한", "\npermissions:\n  contents: read\n\n"),
        ("전체 검사", "run: ./scripts/check.sh\n"),
        (
            "버전 읽기",
            r#"version="$(sed -n 's/^OPENSPEC_REQUIRED="\(.*\)"$/\1/p' init.sh)""#,
        ),
        ("버전 지정", r#"OPENSPEC_VERSION="v$version" sh"#),
        ("버전 비교", r#"[ "$installed" = "$version" ]"#),
    ];
    for (name, text) in expected {
        assert!(workflow.contains(text), "{name}: ci.yml에 {text:?}가 없다");
    }
    assert_eq!(workflow.matches("permissions:").count(), 1);
    assert!(!workflow.contains("secrets."));
}
