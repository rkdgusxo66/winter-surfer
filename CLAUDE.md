# rsi-agent

재귀적 자기개선 에이전트. OpenSpec으로 스펙 주도 개발(SDD)을 한다.

## 규칙

- 동작을 바꾸는 코드는 `openspec/changes/`에 승인된 변경이 있을 때만 작성한다. 없으면 `/openspec-propose`부터 시작한다.
- 제안을 만든 뒤에는 멈추고 사용자의 검토를 기다린다.
- OpenSpec CLI는 이 저장소에 고정된 버전을 쓴다. 스킬 문서의 `openspec ...`은 `npx openspec ...`으로 실행한다.
- 작업을 끝내기 전에 `npm run check`를 통과시킨다.

## 명령

- 설치: `npm ci && uv sync`
- 전체 검사: `npm run check` (스펙 검증, ruff, pyright, pytest)
- 진행 중인 변경 목록: `npx openspec list`
