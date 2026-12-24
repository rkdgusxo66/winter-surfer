//! 커밋 메시지 검사와 커밋 규칙 문서를 확인한다.
//!
//! 실제 `cog`가 필요한 테스트는 `#[ignore]`로 표시하고 CI의 `commits` 작업에서 실행한다.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const TYPES: [&str; 11] = [
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

/// 받은 인자와 표준 입력을 출력하고, 첫 인자가 `FAIL`과 같으면 실패하는 가짜 `cog`.
const STUB: &str = r#"#!/bin/bash
echo "cog $*"
[ "$1" != verify ] || cat
[ "$1" != "$FAIL" ]
"#;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path))
        .unwrap_or_else(|error| panic!("{path}을 읽을 수 있어야 한다: {error}"))
}

/// 비어 있는 임시 디렉터리를 만든다.
fn temp_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// 가짜 `cog`를 `PATH` 앞에 두고 검사 스크립트를 실행한다.
fn run_stubbed(dir: &Path, fail: &str, title: &str) -> (bool, String) {
    let stub = dir.join("cog");
    fs::write(&stub, STUB).unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
    let output = Command::new(Path::new(ROOT).join("scripts/check-commits.sh"))
        .current_dir(dir)
        .env("PATH", path)
        .env("FAIL", fail)
        .env("BASE_SHA", "base")
        .env("HEAD_SHA", "head")
        .env("PR_TITLE", title)
        .output()
        .expect("check-commits.sh를 실행할 수 있어야 한다");
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

#[test]
fn script_checks_commits_and_title() {
    let dir = temp_dir("commits-stub");
    for (fail, expected) in [("", true), ("check", false), ("verify", false)] {
        let (passed, output) = run_stubbed(&dir, fail, "feat: 제목");
        assert_eq!(passed, expected, "실패한 명령: {fail:?}");
        // 하나가 실패해도 둘 다 실행한다.
        assert!(output.contains("cog check base..head\n"), "{output}");
        assert!(
            output.contains("cog verify --file -\nfeat: 제목\n"),
            "{output}"
        );
    }
}

#[test]
fn title_is_never_executed() {
    let dir = temp_dir("commits-injection");
    let title = "feat: $(touch 실행됨) `touch 실행됨`; touch 실행됨";
    let (passed, output) = run_stubbed(&dir, "", title);
    assert!(passed);
    assert!(output.contains(title), "{output}");
    assert!(!dir.join("실행됨").exists());
}

#[test]
fn workflow_matches_spec() {
    let workflow = read(".github/workflows/commits.yml");
    let expected = [
        (
            "실행 조건",
            "\non:\n  pull_request:\n    types: [opened, synchronize, reopened, edited]",
        ),
        ("읽기 권한", "\npermissions:\n  contents: read\n\n"),
        ("필수 검사 이름", "\njobs:\n  commits:\n"),
        ("전체 기록", "fetch-depth: 0"),
        ("체크섬 확인", "sha256sum --check\n"),
        (
            "기준 커밋",
            "BASE_SHA: ${{ github.event.pull_request.base.sha }}\n",
        ),
        (
            "마지막 커밋",
            "HEAD_SHA: ${{ github.event.pull_request.head.sha }}\n",
        ),
        (
            "PR 제목",
            "PR_TITLE: ${{ github.event.pull_request.title }}\n",
        ),
        ("검사 실행", "run: ./scripts/check-commits.sh\n"),
        (
            "실제 cog 테스트",
            "run: cargo test --locked --test commits -- --ignored\n",
        ),
    ];
    for (name, text) in expected {
        assert!(
            workflow.contains(text),
            "{name}: commits.yml에 {text:?}가 없다"
        );
    }
    assert_eq!(workflow.matches("permissions:").count(), 1);
    assert_eq!(workflow.matches("pull_request.title").count(), 1);
    assert!(!workflow.contains("secrets."));
}

#[test]
fn commit_rules_are_documented() {
    for path in ["CLAUDE.md", "README.md", "README.ko.md"] {
        let document = read(path);
        assert!(document.contains("Conventional Commits"), "{path}");
        assert!(document.contains("fix(ci): "), "{path}: 형식 예시가 없다");
        for kind in TYPES {
            assert!(document.contains(&format!("`{kind}`")), "{path}: {kind}");
        }
    }
    assert!(read(".claude/skills/git-commit/SKILL.md").contains("\nname: git-commit\n"));
    assert!(read(".claude/skills/git-commit/LICENSE").contains("MIT License"));
    assert!(read("skills-lock.json").contains("\"github/awesome-copilot\""));
}

/// 검사할 커밋을 쌓는 임시 Git 저장소.
struct Repo(PathBuf);

impl Repo {
    /// 형식에 맞지 않는 예전 커밋 두 개가 있는 저장소를 만든다.
    fn new(name: &str) -> Self {
        let repo = Self(temp_dir(name));
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        repo.commit("예전 커밋");
        repo.commit("예전 커밋 둘");
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(&self.0)
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git을 실행할 수 있어야 한다");
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap().trim().into()
    }

    fn commit(&self, message: &str) -> String {
        self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// 실제 `cog`로 `base` 다음 커밋부터 HEAD까지와 제목을 검사한다.
    fn check(&self, base: &str, title: &str) -> (bool, String) {
        let output = Command::new(Path::new(ROOT).join("scripts/check-commits.sh"))
            .current_dir(&self.0)
            .env("BASE_SHA", base)
            .env("HEAD_SHA", self.git(&["rev-parse", "HEAD"]))
            .env("PR_TITLE", title)
            .output()
            .expect("check-commits.sh를 실행할 수 있어야 한다");
        let text = [output.stdout, output.stderr].concat();
        (
            output.status.success(),
            String::from_utf8_lossy(&text).into_owned(),
        )
    }
}

#[test]
#[ignore = "cog가 필요하다"]
fn message_format_follows_spec() {
    let repo = Repo::new("commits-format");
    let base = repo.git(&["rev-parse", "HEAD"]);
    let mut cases = vec![
        ("feat: 터미널 채팅 추가".to_string(), true),
        ("fix(ci): 버전 비교 수정".into(), true),
        ("feat!: 설정 형식 변경".into(), true),
        ("CI 추가".into(), false),
        ("feat:채팅 추가".into(), false),
        ("feature: 채팅 추가".into(), false),
    ];
    cases.extend(TYPES.map(|kind| (format!("{kind}: 설명"), true)));

    for (message, expected) in cases {
        // 같은 메시지를 PR 제목으로 한 번, 커밋으로 한 번 검사한다.
        repo.git(&["reset", "--quiet", "--hard", &base]);
        repo.commit("chore: 올바른 커밋");
        let (passed, output) = repo.check(&base, &message);
        assert_eq!(passed, expected, "제목 {message:?}\n{output}");

        repo.commit(&message);
        let (passed, output) = repo.check(&base, "chore: 올바른 제목");
        assert_eq!(passed, expected, "커밋 {message:?}\n{output}");
    }
}

#[test]
#[ignore = "cog가 필요하다"]
fn every_new_commit_is_checked() {
    let repo = Repo::new("commits-range");
    let base = repo.git(&["rev-parse", "HEAD"]);
    repo.commit("feat: 하나");
    let (passed, output) = repo.check(&base, "feat: 제목");
    assert!(passed, "예전 커밋은 검사하지 않아야 한다\n{output}");

    let bad = repo.commit("CI 추가");
    repo.commit("feat: 셋");
    let (passed, output) = repo.check(&base, "feat: 제목");
    assert!(!passed);
    assert!(output.contains(&bad), "{output}");
    assert!(output.contains("Missing commit type separator"), "{output}");
}

#[test]
#[ignore = "cog가 필요하다"]
fn merge_commit_is_rejected() {
    let repo = Repo::new("commits-merge");
    repo.git(&["checkout", "--quiet", "-b", "x"]);
    repo.commit("feat: 하나");
    repo.git(&["checkout", "--quiet", "main"]);
    let base = repo.commit("예전 커밋 셋");
    repo.git(&["checkout", "--quiet", "x"]);
    repo.git(&["merge", "--quiet", "--no-ff", "--no-edit", "main"]);
    let (passed, output) = repo.check(&base, "feat: 제목");
    assert!(!passed);
    assert!(output.contains("Merge branch 'main' into x"), "{output}");
    assert!(!output.contains("예전 커밋"), "{output}");
}
