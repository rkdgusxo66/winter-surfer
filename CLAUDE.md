# rsi-agent

재귀적 자기개선(RSI) 에이전트. Rust로 만든다. OpenSpec이 **무엇을 어떻게 만들지**를, 하네스가 **어떤 순서로 만들고 언제 끝난 것으로 볼지**를 관리한다.

## 시작 절차 (Startup Workflow)

코드를 쓰기 전에 순서대로 한다.

1. `./init.sh`로 도구 확인과 전체 검사를 실행한다. 실패하면 새 작업보다 먼저 고친다.
2. `feature_list.json`에서 기능 목록과 상태를 확인한다.
3. `progress.md`를 읽고, `session-handoff.md`에 내용이 있으면 이어서 읽는다.
4. `git log --oneline -5`와 `openspec list`로 최근 작업과 진행 중인 변경을 확인한다.

## 작업 규칙 (Working Rules)

- **한 번에 기능 하나 (One feature at a time)**: `in-progress`는 하나만 둔다.
- **스펙 먼저**: 동작을 바꾸는 코드는 사용자가 승인한 OpenSpec 변경이 있을 때만 쓴다. 제안을 만든 뒤에는 멈추고 검토를 기다린다.
- **범위 지키기 (Stay in scope)**: 현재 기능의 OpenSpec 변경에 없는 일은 하지 않는다. 필요해 보이면 사용자에게 알린다.
- **기능은 사용자가 정한다**: 요청받지 않은 기능을 `feature_list.json`에 추가하지 않는다. 자기개선은 최종 목적이며 기본 기능부터 하나씩 만든다.
- **추측하지 않기**: 정해지지 않은 요구사항은 사용자에게 묻는다.
- **작성 언어는 영어 (Write in English)**: 저장소에 새로 쓰는 문서, 스펙, 코드 주석, 커밋 메시지, PR은 영어로 쓴다. `README.ko.md`만 한국어로 쓴다. 사용자와의 대화 언어에는 적용하지 않는다.
- `README.md`(영어)와 `README.ko.md`(한국어)는 함께 고쳐 내용을 맞춘다.

## 커밋과 PR

- 커밋 메시지와 PR 제목은 [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) 형식으로 쓴다: `feat: add terminal chat`, `fix(ci): correct version check`. 호환성을 깨면 콜론 앞에 `!`를 붙인다.
- 타입은 `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`만 쓴다.
- 이 규칙이 생기기 전의 커밋 메시지는 따라 하지 않는다.
- `main`에는 직접 푸시할 수 없다. 작업 브랜치에서 PR을 열고, 검사를 통과하면 스쿼시나 리베이스로 병합한다.
- PR 브랜치에 `main`을 병합하지 않고 리베이스한다. 병합 커밋은 검사에서 실패한다.

## 기능 하나의 흐름

| 단계 | OpenSpec | `feature_list.json` |
| --- | --- | --- |
| 1. 등록 | 필요하면 `/openspec-explore` | `not-started`로 추가 |
| 2. 제안 | `/openspec-propose` | `change`에 변경 이름 기록 |
| 3. 승인 | 사용자가 `openspec/changes/<이름>/` 검토 | 그대로 |
| 4. 구현 | `/openspec-apply-change` | `in-progress` |
| 5. 완료 | `/openspec-archive-change` | `done`, `evidence` 기록 |

## 완료 기준 (Definition of Done)

아래를 모두 만족할 때만 `done`으로 바꾼다.

- [ ] 스펙의 모든 Scenario를 확인하는 테스트가 있다.
- [ ] `./scripts/check.sh`가 통과했다.
- [ ] OpenSpec 변경을 보관했다.
- [ ] 실행한 명령과 결과를 `evidence`에 적었다.

## 검증 명령 (Verification Commands)

- `./init.sh`: 필요한 도구 확인과 전체 검사
- `./scripts/check.sh`: 스펙 검증, rustfmt, clippy, 빌드, 테스트(하네스 상태 검사 포함)
- `./scripts/check-commits.sh`: 커밋 메시지와 PR 제목 검사. CI가 PR에서 실행한다.

## 세션 종료 (End of Session)

1. `./scripts/check.sh`를 통과시킨다. 통과하지 못하면 그 사실을 `progress.md`에 적는다.
2. `feature_list.json`과 `progress.md`를 갱신한다.
3. 기능을 끝내지 못했으면 `session-handoff.md`를 채운다. 끝냈으면 빈 양식으로 되돌린다.
4. 다음 세션이 `./init.sh`로 바로 시작할 수 있는 깨끗한 상태(clean state)로 커밋한다.
