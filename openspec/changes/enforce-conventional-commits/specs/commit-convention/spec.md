# Spec Delta

## Purpose

커밋 기록만 보고 변경의 종류와 영향을 알 수 있도록, 새로 들어오는 커밋 메시지와 PR 제목이 Conventional Commits 형식을 따르게 한다.

## ADDED Requirements

### Requirement: 커밋 메시지 형식을 검사한다
검사 SHALL 메시지의 첫 줄이 `<타입>: <설명>` 또는 `<타입>(<스코프>): <설명>` 형식일 때만 통과시킨다. 콜론 앞의 `!`는 호환성을 깨는 변경 표시로 MUST 허용한다. 설명의 언어는 제한하지 않는다.

#### Scenario: 올바른 형식
- **WHEN** 메시지가 `feat: 터미널 채팅 추가`, `fix(ci): 버전 비교 수정`, `feat!: 설정 형식 변경` 중 하나다
- **THEN** 검사가 통과한다

#### Scenario: 타입이 없음
- **WHEN** 메시지가 `CI 추가`다
- **THEN** 검사가 실패한다

#### Scenario: 콜론 뒤에 공백이 없음
- **WHEN** 메시지가 `feat:채팅 추가`다
- **THEN** 검사가 실패한다

### Requirement: 정해진 타입만 허용한다
검사 SHALL `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert` 타입만 허용한다.

#### Scenario: 허용된 타입
- **WHEN** 메시지가 위 11개 타입 중 하나로 시작하는 올바른 형식이다
- **THEN** 검사가 통과한다

#### Scenario: 목록에 없는 타입
- **WHEN** 메시지가 `feature: 채팅 추가`다
- **THEN** 검사가 실패한다

### Requirement: PR의 모든 커밋을 검사한다
CI SHALL PR을 만들거나 갱신할 때 그 PR이 `main`에 추가하는 모든 커밋의 메시지를 검사한다. 이미 `main`에 있는 커밋은 MUST NOT 검사한다.

#### Scenario: 중간 커밋이 잘못됨
- **WHEN** 커밋 세 개 중 두 번째만 형식에 맞지 않는다
- **THEN** 검사가 실패한다
- **AND** 잘못된 커밋과 이유가 출력된다

#### Scenario: 예전 커밋은 제외
- **WHEN** `main`에 형식에 맞지 않는 커밋이 있고 PR의 커밋은 모두 형식에 맞다
- **THEN** 커밋 검사가 통과한다

#### Scenario: 병합 커밋
- **WHEN** PR 브랜치에 `Merge branch 'main' into x` 커밋이 있다
- **THEN** 검사가 실패한다

### Requirement: PR 제목을 검사한다
CI SHALL PR을 만들거나 갱신할 때와 제목을 고칠 때 PR 제목을 커밋 메시지와 같은 형식으로 검사한다. 제목은 명령으로 해석되지 않고 MUST 글자 그대로 다뤄진다.

#### Scenario: 제목이 잘못됨
- **WHEN** 모든 커밋은 형식에 맞지만 PR 제목이 `CI 추가`다
- **THEN** 검사가 실패한다

#### Scenario: 제목을 고침
- **WHEN** 잘못된 PR 제목을 올바른 형식으로 고친다
- **THEN** 새 커밋 없이 검사가 다시 실행되어 통과한다

#### Scenario: 제목에 셸 문법이 있음
- **WHEN** PR 제목이 `feat: $(touch 파일) 추가`다
- **THEN** 제목 안의 명령이 실행되지 않는다

### Requirement: 커밋 규칙을 저장소에 적는다
저장소 SHALL 커밋 메시지 형식과 허용하는 타입을 `CLAUDE.md`와 두 README에 적고, 커밋을 만드는 스킬을 출처 및 라이선스와 함께 제공한다.

#### Scenario: 새 세션에서 커밋
- **WHEN** 새 Claude Code 세션이 저장소를 연다
- **THEN** `CLAUDE.md`에서 커밋 메시지 형식을 확인할 수 있다
- **AND** `git-commit` 스킬을 쓸 수 있다
