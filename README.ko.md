# rsi-agent

[English](README.md) | 한국어

재귀적 자기개선(RSI, recursive self-improvement)을 최종 목적으로 하는 에이전트 프로젝트입니다. 기본 기능부터 하나씩 만들어 갑니다. 기능마다 [OpenSpec](https://github.com/Fission-AI/OpenSpec)으로 스펙을 먼저 합의하고 구현합니다. 에이전트 기능은 아직 없습니다.

## 준비

[Rust](https://rustup.rs)와 OpenSpec 2.4.2가 필요합니다. OpenSpec 독립 실행 파일에는 Node.js나 npm이 필요 없습니다.

```bash
curl -fsSL https://openspec.dev/cli/install.sh | OPENSPEC_VERSION=v2.4.2 sh
```

그다음 실행합니다.

```bash
./init.sh
```

필요한 도구가 있는지 확인하고 전체 검사를 실행합니다. 검사만 다시 하려면 `./scripts/check.sh`를 씁니다. `main`에 푸시하거나 PR을 올리면 GitHub Actions가 같은 `./scripts/check.sh`를 실행합니다.

## 개발 흐름

기능 하나를 OpenSpec 변경 하나로 만듭니다. Claude Code에서 아래 순서로 진행합니다.

1. `feature_list.json`에서 다음 기능을 고릅니다. 아이디어를 먼저 정리하려면 `/openspec-explore`를 씁니다.
2. `/openspec-propose <만들 것>`: 제안, 스펙, 설계, 작업 목록을 만듭니다.
3. `openspec/changes/<변경 이름>/`을 검토하고 승인합니다.
4. `/openspec-apply-change`: 작업 목록대로 구현합니다.
5. `/openspec-archive-change`: 변경을 보관하고 기준 스펙에 반영한 뒤, 기능을 `done`으로 바꾸고 증거를 남깁니다.

새로 쓰는 문서, 스펙, 코드 주석, 커밋 메시지, PR은 영어로 작성합니다. 먼저 만든 일부 파일은 아직 한국어입니다.

## 커밋과 PR

`main`에는 직접 푸시할 수 없습니다. PR을 열고 CI를 통과한 뒤 스쿼시나 리베이스로 병합합니다. 다른 사람의 승인은 필요 없습니다.

CI는 PR의 모든 커밋 메시지와 PR 제목이 [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) 형식인지 검사합니다.

```text
feat: add terminal chat
fix(ci): correct version check
```

타입은 `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`만 쓸 수 있습니다. 병합 커밋은 검사에서 실패하므로 브랜치는 리베이스로 갱신합니다. Claude Code에서는 `git-commit` 스킬로 커밋을 만들 수 있습니다.

## 구조

| 경로 | 역할 |
| --- | --- |
| `CLAUDE.md` | 에이전트의 시작 절차, 작업 규칙, 완료 기준 |
| `feature_list.json` | 기능 순서, 상태, 연결된 OpenSpec 변경, 완료 증거 |
| `progress.md` | 현재 상태, 결정, 위험, 세션 기록 |
| `session-handoff.md` | 기능 도중에 멈출 때 쓰는 인계 양식 |
| `init.sh` | 도구 확인과 전체 검사 |
| `scripts/check.sh` | 스펙 검증, rustfmt, clippy, 빌드, 테스트 |
| `.github/workflows/ci.yml` | `main` 푸시와 PR에서 전체 검사를 실행하는 CI |
| `.github/workflows/commits.yml` | PR의 커밋 메시지와 제목을 검사하는 CI |
| `scripts/check-commits.sh` | CI가 실행하는 커밋 메시지와 PR 제목 검사 |
| `tests/harness.rs` | 기능 상태와 OpenSpec 변경이 어긋나면 실패시키는 검사 |
| `openspec/specs/` | 현재 시스템의 기준 스펙 |
| `openspec/changes/` | 진행 중인 변경과 보관된 변경 |
| `openspec/config.yaml` | 스펙 작성 언어와 규칙, 하네스 갱신 지침 |
| `.claude/skills/` | OpenSpec 스킬(`.agents/skills/`의 심볼릭 링크), `harness-creator`, `git-commit` |
| `src/`, `tests/` | Rust 프로그램과 테스트 |

`harness-creator`는 [walkinglabs/learn-harness-engineering](https://github.com/walkinglabs/learn-harness-engineering)(MIT)에서, `git-commit`은 [github/awesome-copilot](https://github.com/github/awesome-copilot)(MIT)에서 가져왔고 출처 커밋은 `skills-lock.json`에 있습니다. `harness-creator`의 스크립트에는 Node.js가 필요하지만, 위 개발 흐름은 그 스크립트를 쓰지 않습니다.

OpenSpec을 올릴 때는 `openspec install`과 `openspec update`를 실행한 뒤 `init.sh`와 두 README의 버전을 바꿉니다.
