//! Checks the commit message check and the documentation of the commit rules.
//!
//! Tests that need the real `cog` are marked `#[ignore]` and run in the `commits` CI job.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const TYPES: [&str; 11] = [
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

/// A fake `cog` that prints its arguments and standard input, and fails if the first argument equals `FAIL`.
const STUB: &str = r#"#!/bin/bash
echo "cog $*"
[ "$1" != verify ] || cat
[ "$1" != "$FAIL" ]
"#;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path))
        .unwrap_or_else(|error| panic!("{path} should be readable: {error}"))
}

/// Creates an empty temporary directory.
fn temp_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs the check script with the fake `cog` first in `PATH`.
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
        .expect("check-commits.sh should be executable");
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

#[test]
fn script_checks_commits_and_title() {
    let dir = temp_dir("commits-stub");
    for (fail, expected) in [("", true), ("check", false), ("verify", false)] {
        let (passed, output) = run_stubbed(&dir, fail, "feat: title");
        assert_eq!(passed, expected, "failed command: {fail:?}");
        // Both commands run even if one fails.
        assert!(output.contains("cog check base..head\n"), "{output}");
        assert!(
            output.contains("cog verify --file -\nfeat: title\n"),
            "{output}"
        );
    }
}

#[test]
fn title_is_never_executed() {
    let dir = temp_dir("commits-injection");
    let title = "feat: $(touch executed) `touch executed`; touch executed";
    let (passed, output) = run_stubbed(&dir, "", title);
    assert!(passed);
    assert!(output.contains(title), "{output}");
    assert!(!dir.join("executed").exists());
}

#[test]
fn workflow_matches_spec() {
    let workflow = read(".github/workflows/commits.yml");
    let expected = [
        (
            "triggers",
            "\non:\n  pull_request:\n    types: [opened, synchronize, reopened, edited]",
        ),
        ("read permission", "\npermissions:\n  contents: read\n\n"),
        ("required check name", "\njobs:\n  commits:\n"),
        ("full history", "fetch-depth: 0"),
        ("checksum verification", "sha256sum --check\n"),
        (
            "base commit",
            "BASE_SHA: ${{ github.event.pull_request.base.sha }}\n",
        ),
        (
            "head commit",
            "HEAD_SHA: ${{ github.event.pull_request.head.sha }}\n",
        ),
        (
            "PR title",
            "PR_TITLE: ${{ github.event.pull_request.title }}\n",
        ),
        ("check run", "run: ./scripts/check-commits.sh\n"),
        (
            "real cog tests",
            "run: cargo test --locked --test commits -- --ignored\n",
        ),
    ];
    for (name, text) in expected {
        assert!(
            workflow.contains(text),
            "{name}: {text:?} is missing from commits.yml"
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
        assert!(
            document.contains("fix(ci): "),
            "{path}: the format example is missing"
        );
        for kind in TYPES {
            assert!(document.contains(&format!("`{kind}`")), "{path}: {kind}");
        }
    }
    assert!(read(".claude/skills/git-commit/SKILL.md").contains("\nname: git-commit\n"));
    assert!(read(".claude/skills/git-commit/LICENSE").contains("MIT License"));
    assert!(read("skills-lock.json").contains("\"github/awesome-copilot\""));
}

/// A temporary Git repository that holds the commits to check.
struct Repo(PathBuf);

impl Repo {
    /// Creates a repository with two old commits that do not follow the format.
    fn new(name: &str) -> Self {
        let repo = Self(temp_dir(name));
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        repo.commit("old commit");
        repo.commit("old commit two");
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(&self.0)
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git should be executable");
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap().trim().into()
    }

    fn commit(&self, message: &str) -> String {
        self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// Uses the real `cog` to check the title and the commits after `base` up to HEAD.
    fn check(&self, base: &str, title: &str) -> (bool, String) {
        let output = Command::new(Path::new(ROOT).join("scripts/check-commits.sh"))
            .current_dir(&self.0)
            .env("BASE_SHA", base)
            .env("HEAD_SHA", self.git(&["rev-parse", "HEAD"]))
            .env("PR_TITLE", title)
            .output()
            .expect("check-commits.sh should be executable");
        let text = [output.stdout, output.stderr].concat();
        (
            output.status.success(),
            String::from_utf8_lossy(&text).into_owned(),
        )
    }
}

#[test]
#[ignore = "requires cog"]
fn message_format_follows_spec() {
    let repo = Repo::new("commits-format");
    let base = repo.git(&["rev-parse", "HEAD"]);
    let mut cases = vec![
        ("feat: add terminal chat".to_string(), true),
        ("feat: add café menu".into(), true),
        ("fix(ci): correct version check".into(), true),
        ("feat!: change config format".into(), true),
        ("Add CI".into(), false),
        ("feat:add chat".into(), false),
        ("feature: add chat".into(), false),
    ];
    cases.extend(TYPES.map(|kind| (format!("{kind}: description"), true)));

    for (message, expected) in cases {
        // Check the same message once as the PR title and once as a commit.
        repo.git(&["reset", "--quiet", "--hard", &base]);
        repo.commit("chore: valid commit");
        let (passed, output) = repo.check(&base, &message);
        assert_eq!(passed, expected, "title {message:?}\n{output}");

        repo.commit(&message);
        let (passed, output) = repo.check(&base, "chore: valid title");
        assert_eq!(passed, expected, "commit {message:?}\n{output}");
    }
}

#[test]
#[ignore = "requires cog"]
fn every_new_commit_is_checked() {
    let repo = Repo::new("commits-range");
    let base = repo.git(&["rev-parse", "HEAD"]);
    repo.commit("feat: one");
    let (passed, output) = repo.check(&base, "feat: title");
    assert!(passed, "old commits should not be checked\n{output}");

    let bad = repo.commit("Add CI");
    repo.commit("feat: three");
    let (passed, output) = repo.check(&base, "feat: title");
    assert!(!passed);
    assert!(output.contains(&bad), "{output}");
    assert!(output.contains("Missing commit type separator"), "{output}");
}

#[test]
#[ignore = "requires cog"]
fn merge_commit_is_rejected() {
    let repo = Repo::new("commits-merge");
    repo.git(&["checkout", "--quiet", "-b", "x"]);
    repo.commit("feat: one");
    repo.git(&["checkout", "--quiet", "main"]);
    let base = repo.commit("old commit three");
    repo.git(&["checkout", "--quiet", "x"]);
    repo.git(&["merge", "--quiet", "--no-ff", "--no-edit", "main"]);
    let (passed, output) = repo.check(&base, "feat: title");
    assert!(!passed);
    assert!(output.contains("Merge branch 'main' into x"), "{output}");
    assert!(!output.contains("old commit"), "{output}");
}
