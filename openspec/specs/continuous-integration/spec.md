# continuous-integration Specification

## Purpose

저장소에 올라온 코드가 프로젝트의 전체 검사를 통과하는지 GitHub에서 자동으로 확인하고, 그 결과를 커밋과 PR에 표시해 깨진 코드를 일찍 발견하게 한다.

## Requirements

### Requirement: 코드가 올라오면 자동으로 검사한다
CI SHALL `main` 브랜치에 푸시할 때와 PR을 만들거나 갱신할 때 사람의 조작 없이 실행된다.

#### Scenario: main에 푸시
- **WHEN** `main` 브랜치에 커밋을 푸시한다
- **THEN** 그 커밋에 대해 CI가 실행된다

#### Scenario: PR 생성과 갱신
- **WHEN** PR을 만들거나 PR 브랜치에 커밋을 추가한다
- **THEN** 그 PR에 대해 CI가 실행된다

### Requirement: 로컬과 같은 전체 검사를 실행한다
CI SHALL 로컬 전체 검사와 같은 명령인 `./scripts/check.sh`를 실행한다. 전체 검사는 스펙 검증, 형식 검사, 린트, 빌드, 테스트를 MUST 포함한다.

#### Scenario: 모든 검사 통과
- **WHEN** 다섯 가지 검사가 모두 성공한다
- **THEN** 전체 검사가 성공으로 끝난다

#### Scenario: 검사 하나가 실패
- **WHEN** 다섯 가지 검사 중 하나라도 실패한다
- **THEN** 전체 검사가 실패로 끝난다
- **AND** CI 결과가 실패로 표시된다

### Requirement: 저장소가 정한 OpenSpec 버전을 쓴다
CI SHALL `init.sh`에 적힌 버전의 OpenSpec으로 스펙을 검증한다.

#### Scenario: 버전 일치
- **WHEN** CI가 OpenSpec을 설치한다
- **THEN** 설치된 버전이 `init.sh`에 적힌 버전과 같다

#### Scenario: 버전 불일치
- **WHEN** 설치된 버전이 `init.sh`에 적힌 버전과 다르다
- **THEN** CI가 실패한다

### Requirement: 읽기 권한만 쓴다
CI SHALL 저장소 내용을 읽는 권한만으로 실행되며, 저장소를 바꾸는 권한과 비밀 값을 요구하지 않는다.

#### Scenario: 권한 제한
- **WHEN** CI가 실행된다
- **THEN** 부여된 저장소 권한은 내용 읽기뿐이다
