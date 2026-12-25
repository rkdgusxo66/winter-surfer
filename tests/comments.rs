use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const COPIED_SKILLS: [&str; 2] = [".claude/skills/", ".agents/skills/"];

fn comment_lines(source: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    let mut start = 0;
    for token in tokenize(source, FrontmatterAllowed::No) {
        if matches!(
            token.kind,
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        ) {
            lines.push(source[..start].matches('\n').count() + 1);
        }
        start += token.len as usize;
    }
    lines
}

fn own_rust_files(root: &Path) -> Vec<String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--cached", "--others"])
        .arg("--exclude-standard")
        .output()
        .expect("git should be executable");
    assert!(output.status.success(), "git ls-files: {output:?}");
    String::from_utf8(output.stdout)
        .expect("file names should be UTF-8")
        .split_terminator('\0')
        .filter(|path| path.ends_with(".rs"))
        .filter(|path| !COPIED_SKILLS.iter().any(|skills| path.starts_with(skills)))
        .filter(|path| root.join(path).exists())
        .map(String::from)
        .collect()
}

fn find_comments(root: &Path) -> Vec<String> {
    own_rust_files(root)
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(root.join(path))
                .unwrap_or_else(|error| panic!("{path} should be readable: {error}"));
            comment_lines(&source)
                .into_iter()
                .map(move |line| format!("{path}:{line}"))
        })
        .collect()
}

fn empty_git_repository(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let status = Command::new("git")
        .current_dir(&root)
        .args(["init", "--quiet"])
        .status()
        .expect("git should be executable");
    assert!(status.success());
    root
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn every_kind_of_comment_is_found() {
    let cases = [
        ("fn a() {}\n// note\n", 2),
        ("let a = 1; // note", 1),
        ("\n\n/* note */", 3),
        ("fn a() {}\n/* one /* two */\nthree */", 2),
        ("/// note\nfn a() {}", 1),
        ("//! note", 1),
        ("/** note */\nfn a() {}", 1),
    ];
    for (source, line) in cases {
        assert_eq!(comment_lines(source), [line], "{source:?}");
    }
}

#[test]
fn code_and_strings_are_not_comments() {
    let sources = [
        "fn a() -> i32 { 4 / 2 }",
        r#"let url = "https://example.com";"#,
        r#"let text = "/* note */ // note";"#,
        r##"let raw = r#"say "hi" // note /* note */"#;"##,
    ];
    for source in sources {
        assert_eq!(comment_lines(source), Vec::<usize>::new(), "{source:?}");
    }
}

#[test]
fn only_own_rust_files_are_checked() {
    let root = empty_git_repository("comments-scope");
    write(&root, ".gitignore", "/target/\n");
    write(&root, "src/clean.rs", "fn a() {}\n");
    for path in [
        "target/debug/build/dependency/out/generated.rs",
        ".claude/skills/copied/example.rs",
        ".agents/skills/copied/example.rs",
    ] {
        write(&root, path, "// note\n");
    }
    for path in ["run.sh", "ci.yml", "Cargo.toml", "README.md"] {
        write(&root, path, "# note\n");
    }
    assert_eq!(own_rust_files(&root), ["src/clean.rs"]);
    assert_eq!(find_comments(&root), Vec::<String>::new());

    write(&root, "src/new.rs", "fn a() {}\n// note\n");
    write(&root, "tools/deep/other.rs", "/// note\nfn a() {}\n");
    assert_eq!(
        find_comments(&root),
        ["src/new.rs:2", "tools/deep/other.rs:1"]
    );
}

#[test]
fn repository_has_no_comments() {
    let comments = find_comments(Path::new(ROOT));
    assert!(
        comments.is_empty(),
        "comments are not allowed in Rust code:\n{}",
        comments.join("\n")
    );
}

#[test]
fn comment_rule_is_documented() {
    let rules = fs::read_to_string(Path::new(ROOT).join("CLAUDE.md")).unwrap();
    assert!(rules.contains("**No comments in Rust code**"));
}
