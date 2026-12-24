# Design

## Context

- 전체 검사는 이미 `./scripts/check.sh` 하나에 모여 있다. 필요한 도구는 Rust(`rust-toolchain.toml`의 `stable`, rustfmt, clippy)와 OpenSpec이다.
- OpenSpec 버전은 `init.sh`의 `OPENSPEC_REQUIRED`에 적혀 있다.
- OpenSpec 공식 설치 스크립트는 독립 실행 파일을 GitHub 릴리스에서 받아 체크섬을 확인하고 `~/.local/bin`에 둔다. 스크립트 내용은 확인했지만, 이 방법으로 2.4.2를 실제로 설치해 본 적은 없다.
- 의존성은 테스트용 `serde_json`뿐이고 전체 컴파일은 몇 초면 끝난다.

## Goals / Non-Goals

**Goals:**

- 검사 목록을 한 곳(`scripts/check.sh`)에만 둔다.
- OpenSpec 버전을 한 곳(`init.sh`)에만 둔다.

**Non-Goals:**

- 검사별로 작업을 나누어 병렬로 실행하기

## Decisions

### 작업 하나에서 `./scripts/check.sh`를 실행한다

`ubuntu-latest`에서 체크아웃, Rust 준비, OpenSpec 설치, `./scripts/check.sh` 순서로 실행한다. 검사마다 단계를 나누면 GitHub 화면에서 구분하기 쉽지만, 검사 목록이 두 곳에 생겨 로컬과 CI가 어긋날 수 있다.

### 빌드는 `check.sh`에 넣는다

`cargo build --locked`를 clippy와 테스트 사이에 추가한다. CI에만 넣으면 로컬 검사와 달라진다. 테스트가 이어서 같은 결과물을 쓰므로 늘어나는 시간은 작다.

### OpenSpec은 공식 설치 스크립트로 설치한다

`init.sh`에서 `OPENSPEC_REQUIRED` 값을 읽어 `OPENSPEC_VERSION`으로 넘기고, `~/.local/bin`을 `GITHUB_PATH`에 추가한다. 설치 후 `openspec --version`이 그 값과 다르면 실패시킨다. README가 안내하는 방법과 같고 Node.js가 필요 없다. npm 설치는 프로젝트가 npm을 쓰지 않기로 했으므로 고르지 않았다.

### Rust는 실행 환경의 rustup을 쓴다

`rustup toolchain install`이 `rust-toolchain.toml`을 읽어 도구를 준비한다. 별도의 Rust 설치용 액션은 쓰지 않는다. 외부 액션은 GitHub 공식 `actions/checkout@v7` 하나다.

### 푸시 실행은 `main`으로 제한한다

모든 브랜치의 푸시에 실행하면 PR이 열린 브랜치에서 같은 검사가 두 번 돈다. PR 없이 올린 작업 브랜치는 검사되지 않는다.

### 캐시는 넣지 않는다

지금은 컴파일이 몇 초라 캐시의 이득이 거의 없다. 의존성이 늘어 느려지면 별도 변경으로 다룬다.

### 테스트 방법

`tests/ci.rs`에 둔다.

- 가짜 `openspec`과 `cargo`를 `PATH` 앞에 두고 `scripts/check.sh`를 실행해, 다섯 검사가 모두 호출되는지와 어느 하나가 실패하면 전체가 실패하는지 확인한다.
- 워크플로 파일을 읽어 실행 조건, `./scripts/check.sh` 호출, `init.sh`에서 버전 읽기와 비교, 읽기 권한을 확인한다. YAML 파서는 추가하지 않고 필요한 줄이 있는지 본다.

GitHub에서만 확인할 수 있는 동작은 실제 실행 기록으로 확인한다.

## Risks / Trade-offs

- [독립 실행 파일 설치가 실제로는 실패할 수 있다] → 첫 PR의 CI 실행에서 확인한다. 실패하면 원인을 알리고 설치 방법을 다시 정한다.
- [설치 스크립트는 버전이 고정되지 않은 주소에서 받는다] → CI에는 읽기 권한만 주고 비밀 값을 두지 않는다. 실행 파일의 버전은 설치 후 확인한다.
- [`stable` Rust가 새 버전으로 바뀌면 코드 변경 없이 clippy가 실패할 수 있다] → 실패하면 그때 고친다. 버전 고정은 이번 범위가 아니다.
- [외부 사이트나 GitHub 장애로 CI가 실패할 수 있다] → 다시 실행한다.

## Migration Plan

사용자의 허락을 받아 작업 브랜치를 푸시하고 PR을 열어 CI 실행을 확인한 뒤 병합한다. 되돌리려면 `.github/workflows/ci.yml`을 삭제한다.
