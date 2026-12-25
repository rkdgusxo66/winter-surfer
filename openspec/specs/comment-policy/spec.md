# comment-policy Specification

## Purpose

Keep comments out of the repository's own Rust code so that explanations live in names, tests, and documents, where they are easier to keep true.

## Requirements

### Requirement: Fail when Rust code contains a comment
The full check SHALL fail when a checked file contains a comment. Whole-line comments, comments after code, block comments, and doc comments MUST all count as comments.

#### Scenario: No comments
- **WHEN** no checked file contains a comment
- **THEN** the comment check passes

#### Scenario: Ordinary comments
- **WHEN** a checked file contains `// note` on its own line, `let a = 1; // note`, or `/* note */`
- **THEN** the comment check fails

#### Scenario: Doc comments
- **WHEN** a checked file contains `/// note`, `//! note`, or `/** note */`
- **THEN** the comment check fails

### Requirement: Do not mistake strings for comments
The check MUST NOT report comment characters that are part of a string.

#### Scenario: Comment characters inside strings
- **WHEN** `//` or `/*` appears only inside a string or a raw string, such as `"https://example.com"`
- **THEN** the comment check passes

### Requirement: Check only the repository's own Rust code
The check SHALL cover every `.rs` file in the repository that Git does not ignore. It MUST NOT cover external code, which is dependency crates and the skills in `.claude/skills/` and `.agents/skills/`.

#### Scenario: New file
- **WHEN** a new `.rs` file that contains a comment is added in any other directory
- **THEN** the comment check fails without a configuration change

#### Scenario: External code
- **WHEN** a dependency crate, ignored build output, or a copied skill contains a Rust comment
- **THEN** the comment check does not report it

#### Scenario: Other file types
- **WHEN** a shell, YAML, TOML, or Markdown file contains a line such as `# note`
- **THEN** the comment check does not report it

### Requirement: Report every comment
When the check fails, it SHALL show the file path and line number of every comment it found.

#### Scenario: Comments in several files
- **WHEN** two files contain one comment each
- **THEN** the failure output shows the path and line number of both comments
