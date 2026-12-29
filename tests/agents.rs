use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const DOCUMENTS: [&str; 3] = ["AGENTS.md", "README.md", "README.ko.md"];

const SECTIONS: [&str; 4] = [
    "## Startup Workflow",
    "## Working Rules",
    "## Commits and PRs",
    "## Definition of Done",
];

fn entries(path: &Path) -> BTreeSet<String> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .map(|entry| entry.expect("directory entry should be readable"))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

fn agent_specific_commands(document: &str, skills: &BTreeSet<String>) -> Vec<String> {
    document
        .split(|c: char| c.is_whitespace() || "`()<>\"'.,:;".contains(c))
        .filter(|word| {
            word.strip_prefix(['/', '$'])
                .is_some_and(|name| skills.contains(name))
        })
        .map(String::from)
        .collect()
}

fn find_problems(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let read = |path: &str| fs::read_to_string(root.join(path)).unwrap_or_default();

    if read("CLAUDE.md").trim() != "@AGENTS.md" {
        problems.push("CLAUDE.md must contain only @AGENTS.md".into());
    }
    let rules = read("AGENTS.md");
    for text in SECTIONS
        .into_iter()
        .chain([".agents/skills/<name>/SKILL.md"])
    {
        if !rules.contains(text) {
            problems.push(format!("AGENTS.md: '{text}' is missing"));
        }
    }

    let shared = root.join(".agents/skills");
    let claude = root.join(".claude/skills");
    let skills: BTreeSet<String> = entries(&shared)
        .into_iter()
        .filter(|name| shared.join(name).join("SKILL.md").is_file())
        .collect();
    for name in skills.union(&entries(&claude)) {
        let expected = Path::new("../../.agents/skills").join(name);
        if !skills.contains(name) {
            problems.push(format!("skill '{name}' is not in .agents/skills"));
        } else if fs::read_link(claude.join(name)).ok() != Some(expected) {
            problems.push(format!("skill '{name}' is not linked from .claude/skills"));
        }
    }

    for path in DOCUMENTS {
        for command in agent_specific_commands(&read(path), &skills) {
            problems.push(format!("{path}: '{command}' works in only some agents"));
        }
    }
    problems
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn valid_repository(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    let rules = format!(
        "{}\nUse `openspec-propose`: .agents/skills/<name>/SKILL.md\n",
        SECTIONS.join("\n")
    );
    write(&root, "AGENTS.md", &rules);
    write(&root, "CLAUDE.md", "@AGENTS.md\n");
    write(&root, "README.md", "Review `openspec/changes/<name>/`.\n");
    write(&root, "README.ko.md", "");
    write(&root, ".agents/skills/.openspec-target", "claude\n");
    write(&root, ".agents/skills/openspec-propose/SKILL.md", "skill\n");
    fs::create_dir_all(root.join(".claude/skills")).unwrap();
    symlink(
        "../../.agents/skills/openspec-propose",
        root.join(".claude/skills/openspec-propose"),
    )
    .unwrap();
    root
}

fn only_problem(root: &Path) -> String {
    let problems = find_problems(root);
    assert_eq!(problems.len(), 1, "{problems:?}");
    problems[0].clone()
}

#[test]
fn shared_layout_has_no_problems() {
    let root = valid_repository("agents-valid");
    assert_eq!(find_problems(&root), Vec::<String>::new());
    let skill = root.join(".claude/skills/openspec-propose/SKILL.md");
    assert_eq!(fs::read_to_string(skill).unwrap(), "skill\n");
}

#[test]
fn rules_outside_the_shared_file_are_reported() {
    let root = valid_repository("agents-rules");
    write(&root, "CLAUDE.md", "@AGENTS.md\n\n- Extra rule\n");
    assert!(only_problem(&root).contains("CLAUDE.md"));

    write(&root, "CLAUDE.md", "@AGENTS.md\n");
    let rules = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    write(&root, "AGENTS.md", &rules.replace(SECTIONS[1], ""));
    assert!(only_problem(&root).contains(SECTIONS[1]));
}

#[test]
fn skill_stored_only_for_claude_code_is_reported() {
    let root = valid_repository("agents-claude-only");
    write(&root, ".claude/skills/private/SKILL.md", "skill\n");
    assert!(only_problem(&root).contains("'private' is not in .agents/skills"));
}

#[test]
fn missing_link_and_copy_are_reported() {
    let root = valid_repository("agents-link");
    let expected = "'openspec-propose' is not linked";
    fs::remove_file(root.join(".claude/skills/openspec-propose")).unwrap();
    assert!(only_problem(&root).contains(expected));

    write(&root, ".claude/skills/openspec-propose/SKILL.md", "skill\n");
    assert!(only_problem(&root).contains(expected));
}

#[test]
fn agent_specific_command_is_reported_in_every_document() {
    let root = valid_repository("agents-commands");
    for path in DOCUMENTS {
        let original = fs::read_to_string(root.join(path)).unwrap();
        for command in ["/openspec-propose", "$openspec-propose"] {
            write(&root, path, &format!("{original}Run `{command} <idea>`.\n"));
            let problem = only_problem(&root);
            assert!(problem.starts_with(path), "{problem}");
            assert!(problem.contains(command), "{problem}");
        }
        write(&root, path, &original);
    }
}

#[test]
fn repository_works_with_every_agent() {
    let problems = find_problems(Path::new(ROOT));
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}
