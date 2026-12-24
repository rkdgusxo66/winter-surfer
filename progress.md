# 진행 기록

## 현재 상태 (Current State)

- **Last Updated:** 2026-12-24
- **진행 중인 기능:** 없음
- **다음 할 일 (Next):** 사용자가 다음 기능을 정하기를 기다린다.

## 막힌 점과 위험 (Blockers / Risks)

- 에이전트 구조와 사용할 모델이 정해지지 않았다.
- Python 3.13은 임시로 고른 언어다. 사용자가 확정하지 않았다.
- `npm audit`에 `tar` 관련 경고가 있다. OpenSpec의 간접 의존성이며 개발 도구에만 쓰인다.

## 결정 (Decisions)

- 자기개선은 최종 목적이다. 기본 기능부터 차근차근 만들고, 기능은 사용자가 하나씩 추가한다.
- 기능 하나는 OpenSpec 변경 하나에 대응한다. 세부 작업은 OpenSpec의 `tasks.md`에만 적고 `feature_list.json`에 다시 적지 않는다.

## 세션 기록

### 2026-12-24

- OpenSpec 환경을 만들고 `harness-creator` 스킬로 하네스를 추가했다.
