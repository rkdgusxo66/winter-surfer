# Proposal

## Why

커밋 메시지 형식이 정해져 있지 않아 기록만 보고는 기능 추가인지 수정인지 구분하기 어렵다. 앞으로 기능을 하나씩 쌓기 전에 [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) 형식을 정하고, 지키지 않은 커밋이 `main`에 들어가지 못하게 한다.

## What Changes

- PR을 만들거나 갱신할 때, 그리고 PR 제목을 고칠 때 CI가 PR의 모든 커밋 메시지와 PR 제목을 검사한다.
- 형식은 `feat: 설명`, `fix(ci): 설명`이다. 설명은 한국어로 써도 된다. 이미 `main`에 있는 커밋은 검사하지 않는다.
- **BREAKING** `main`에 직접 푸시할 수 없다. 작은 수정도 PR을 거치고 CI를 통과해야 병합된다. 관리자도 예외가 아니다. 다른 사람의 승인은 요구하지 않는다.
- 커밋을 만들 때 쓰는 `git-commit` 스킬([github/awesome-copilot](https://github.com/github/awesome-copilot/tree/main/skills/git-commit), MIT)을 저장소에 추가한다.
- `CLAUDE.md`와 두 README에 커밋 규칙과 PR 흐름을 적는다.

이번 변경에서 다루지 않는 범위:

- 이미 있는 커밋 메시지 고치기
- 커밋 전에 로컬에서 막는 Git 훅
- 변경 기록(changelog)과 버전 번호 자동 생성
- 커밋 작성자와 이메일 검사

## Capabilities

### New Capabilities

- `commit-convention`: PR의 커밋 메시지와 제목이 정해진 형식을 따르는지 자동으로 확인한다.
- `main-protection`: 검사를 통과한 PR만 `main`에 들어가게 한다.

### Modified Capabilities

없음. 기존 `continuous-integration`의 전체 검사는 그대로 둔다.

## Impact

- 새 파일: `.github/workflows/commits.yml`, `scripts/check-commits.sh`, `tests/commits.rs`, `.claude/skills/git-commit/`
- 수정: `skills-lock.json`, `CLAUDE.md`, `README.md`, `README.ko.md`
- GitHub 저장소 설정: `main` 규칙 세트(ruleset) 추가
- 외부 의존: CI에서만 쓰는 Rust 도구 `cocogitto`. 로컬에는 설치하지 않아도 된다.
- Rust 프로그램의 동작과 의존성은 바뀌지 않는다.
