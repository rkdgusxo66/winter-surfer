# Spec Delta

## Purpose

검사를 거치지 않은 변경이 `main`에 들어가지 못하게 해서, `main`의 코드와 커밋 기록이 항상 프로젝트 규칙을 만족하게 한다.

## ADDED Requirements

### Requirement: main은 PR로만 바꾼다
저장소 SHALL `main`에 대한 직접 푸시, 강제 푸시, 삭제를 거부한다. 이 규칙은 저장소 관리자에게도 MUST 적용된다.

#### Scenario: 직접 푸시
- **WHEN** 관리자가 PR 없이 `main`에 커밋을 푸시한다
- **THEN** GitHub가 푸시를 거부한다

#### Scenario: 규칙 확인
- **WHEN** `main`에 적용된 규칙을 GitHub API로 조회한다
- **THEN** PR 필수, 강제 푸시 금지, 삭제 금지가 켜져 있다
- **AND** 우회할 수 있는 사용자가 없다

### Requirement: 검사를 통과해야 병합한다
저장소 SHALL 전체 검사와 커밋 메시지 검사가 모두 통과한 PR만 병합하게 한다.

#### Scenario: 검사 실패
- **WHEN** 두 검사 중 하나라도 실패했거나 아직 끝나지 않았다
- **THEN** PR을 병합할 수 없다

#### Scenario: 검사 통과
- **WHEN** 두 검사가 모두 통과했다
- **THEN** 다른 사람의 승인 없이 PR을 병합할 수 있다

### Requirement: 병합 커밋을 만들지 않는다
저장소 SHALL `main`에 스쿼시 또는 리베이스 방식의 병합만 허용한다.

#### Scenario: 병합 방식
- **WHEN** PR을 병합 커밋 방식으로 병합하려 한다
- **THEN** GitHub가 병합을 거부한다
