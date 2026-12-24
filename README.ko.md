# rsi-agent

[English](README.md) | 한국어

재귀적 자기개선(RSI, recursive self-improvement)을 최종 목적으로 하는 에이전트 프로젝트입니다. 기본 기능부터 하나씩 만들어 갑니다. 기능마다 [OpenSpec](https://github.com/Fission-AI/OpenSpec)으로 스펙을 먼저 합의하고 구현합니다. 에이전트 기능은 아직 없습니다.

## 준비

Node.js 22.20 이상과 [uv](https://docs.astral.sh/uv/)가 필요합니다.

```bash
./init.sh
```

설치부터 전체 검사까지 한 번에 실행합니다. 검사만 다시 하려면 `npm run check`를 씁니다.

## 개발 흐름

기능 하나를 OpenSpec 변경 하나로 만듭니다. Claude Code에서 아래 순서로 진행합니다.

1. `feature_list.json`에서 다음 기능을 고릅니다. 아이디어를 먼저 정리하려면 `/openspec-explore`를 씁니다.
2. `/openspec-propose <만들 것>`: 제안, 스펙, 설계, 작업 목록을 만듭니다.
3. `openspec/changes/<변경 이름>/`을 검토하고 승인합니다.
4. `/openspec-apply-change`: 작업 목록대로 구현합니다.
5. `/openspec-archive-change`: 변경을 보관하고 기준 스펙에 반영한 뒤, 기능을 `done`으로 바꾸고 증거를 남깁니다.

스펙과 에이전트 지침은 한국어로 작성합니다.

## 구조

| 경로 | 역할 |
| --- | --- |
| `CLAUDE.md` | 에이전트의 시작 절차, 작업 규칙, 완료 기준 |
| `feature_list.json` | 기능 순서, 상태, 연결된 OpenSpec 변경, 완료 증거 |
| `progress.md` | 현재 상태, 결정, 위험, 세션 기록 |
| `session-handoff.md` | 기능 도중에 멈출 때 쓰는 인계 양식 |
| `init.sh` | 설치와 전체 검사 |
| `scripts/check_harness.py` | 기능 상태와 OpenSpec 변경이 어긋나면 실패시키는 검사 |
| `openspec/specs/` | 현재 시스템의 기준 스펙 |
| `openspec/changes/` | 진행 중인 변경과 보관된 변경 |
| `openspec/config.yaml` | 스펙 작성 언어와 규칙, 하네스 갱신 지침 |
| `.claude/skills/` | OpenSpec 스킬(`.agents/skills/`의 심볼릭 링크)과 `harness-creator` |
| `src/rsi_agent/`, `tests/` | Python 패키지와 테스트 |

`harness-creator`는 [walkinglabs/learn-harness-engineering](https://github.com/walkinglabs/learn-harness-engineering)(MIT)에서 가져왔고 출처 커밋은 `skills-lock.json`에 있습니다. `npm run harness:audit`로 하네스 구성을 점검합니다.

OpenSpec을 올릴 때는 `package.json`의 버전을 바꾸고 `npm install && npx openspec update`를 실행합니다.
