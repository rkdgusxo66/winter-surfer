# 진행 기록

## 현재 상태 (Current State)

- **Last Updated:** 2026-12-24
- **진행 중인 기능:** `feat-003` 컨벤셔널 커밋 강제
- **다음 할 일 (Next):** `enforce-conventional-commits`의 작업 3.2부터 이어 간다. 푸시와 PR, `main` 규칙 세트가 남았다.

## 막힌 점과 위험 (Blockers / Risks)

- 에이전트 구조와 사용할 모델이 정해지지 않았다.

## 결정 (Decisions)

- 구현 언어는 Rust다. npm과 Python은 쓰지 않고, OpenSpec은 Node.js가 필요 없는 독립 실행 파일을 쓴다.
- 자기개선은 최종 목적이다. 기본 기능부터 차근차근 만들고, 기능은 사용자가 하나씩 추가한다.
- 기능 하나는 OpenSpec 변경 하나에 대응한다. 세부 작업은 OpenSpec의 `tasks.md`에만 적고 `feature_list.json`에 다시 적지 않는다.

## 세션 기록

### 2026-12-24

- OpenSpec 환경을 만들고 `harness-creator` 스킬로 하네스를 추가했다.
- 임시로 잡았던 Python과 npm 구성을 Rust로 바꿨다.
- CI를 `feat-002`로 등록하고 OpenSpec 변경 `add-ci`를 제안했다. 승인을 받아 구현했고, PR 1에서 CI가 통과한 것을 확인한 뒤 변경을 보관했다.
- 컨벤셔널 커밋 강제를 `feat-003`으로 등록하고 OpenSpec 변경 `enforce-conventional-commits`를 제안했다. 승인을 받아 커밋 검사, 스킬, 문서를 구현했다.
