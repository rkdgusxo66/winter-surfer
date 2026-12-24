# Proposal

## Why

지금은 검사를 각자 컴퓨터에서 직접 실행해야만 문제를 알 수 있어서, 검사를 빠뜨린 코드가 `main`에 들어갈 수 있다. 앞으로 기능을 하나씩 쌓기 전에 GitHub가 같은 검사를 자동으로 실행하게 한다.

## What Changes

- `main`에 푸시하거나 PR을 만들고 갱신할 때마다 GitHub Actions가 전체 검사를 실행한다.
- CI는 로컬과 같은 `./scripts/check.sh`를 실행한다: OpenSpec 스펙 검증, 형식, clippy, 테스트.
- `./scripts/check.sh`에 빌드(`cargo build`)를 추가한다. 로컬 검사에도 함께 적용된다.
- 두 README에 CI를 설명한다.

이번 변경에서 다루지 않는 범위:

- 빌드 캐시, 의존성 보안 검사(`cargo audit`, `cargo deny`)
- 여러 운영체제나 여러 Rust 버전에서의 검사
- 릴리스와 배포
- CI를 통과해야만 병합할 수 있게 하는 브랜치 보호 설정

## Capabilities

### New Capabilities

- `continuous-integration`: 저장소에 올라온 코드를 자동으로 검사하고 결과를 GitHub에 표시한다.

### Modified Capabilities

없음.

## Impact

- 새 파일: `.github/workflows/ci.yml`, `tests/ci.rs`
- 수정: `scripts/check.sh`, `README.md`, `README.ko.md`
- 외부 의존: GitHub Actions의 Ubuntu 실행 환경, `actions/checkout`, OpenSpec 공식 설치 스크립트
- Rust 프로그램의 동작과 의존성은 바뀌지 않는다.
