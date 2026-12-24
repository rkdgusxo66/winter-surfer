# rsi-agent

재귀적 자기개선(recursive self-improvement) 에이전트 프로젝트입니다. [OpenSpec](https://github.com/Fission-AI/OpenSpec)으로 스펙을 먼저 합의하고 구현합니다. 에이전트 기능은 아직 없습니다.

## 준비

Node.js 22.20 이상과 [uv](https://docs.astral.sh/uv/)가 필요합니다.

```bash
npm ci
uv sync
npm run check
```

## 개발 흐름

Claude Code에서 아래 순서로 진행합니다.

1. `/openspec-explore`: 아이디어와 선택지를 정리합니다.
2. `/openspec-propose <만들 것>`: 제안, 스펙, 설계, 작업 목록을 만듭니다.
3. `openspec/changes/<변경 이름>/`을 검토하고 고칩니다.
4. `/openspec-apply-change`: 작업 목록대로 구현합니다.
5. `/openspec-archive-change`: 완료한 변경을 보관하고 `openspec/specs/`에 반영합니다.

## 구조

| 경로 | 내용 |
| --- | --- |
| `openspec/specs/` | 현재 시스템의 기준 스펙 |
| `openspec/changes/` | 진행 중인 변경과 보관된 변경 |
| `openspec/config.yaml` | 스펙 작성 언어, 프로젝트 맥락, 작성 규칙 |
| `.agents/skills/` | OpenSpec 스킬 (`.claude/skills/`는 심볼릭 링크) |
| `src/rsi_agent/`, `tests/` | Python 패키지와 테스트 |

OpenSpec을 올릴 때는 `package.json`의 버전을 바꾸고 `npm install && npx openspec update`를 실행합니다.
