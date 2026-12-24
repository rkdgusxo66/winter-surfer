# Tasks

## 1. 전체 검사

- [x] 1.1 `scripts/check.sh`에 `cargo build --locked`를 추가하고, 실행 출력에 빌드가 나오는지 확인한다
- [x] 1.2 `tests/ci.rs`에 가짜 `openspec`과 `cargo`로 `check.sh`를 실행하는 테스트를 추가하고, 다섯 검사 모두 성공과 각 검사 하나씩 실패하는 경우가 통과하는지 확인한다

## 2. GitHub Actions

- [x] 2.1 `.github/workflows/ci.yml`을 추가하고, 2.2의 테스트가 통과하는지 확인한다
- [x] 2.2 `tests/ci.rs`에 실행 조건, `./scripts/check.sh` 호출, OpenSpec 버전 읽기와 비교, 읽기 권한을 확인하는 테스트를 추가하고 `cargo test --test ci`로 확인한다
- [x] 2.3 `README.md`와 `README.ko.md`에 CI 설명과 `.github/workflows/ci.yml` 경로를 추가하고, 두 문서의 내용이 같은지 확인한다

## 3. 통합 확인

- [x] 3.1 사용자의 허락을 받아 푸시하고 PR을 연 뒤, CI가 자동으로 실행되어 통과하는지와 설치된 OpenSpec 버전을 실행 기록에서 확인한다
- [x] 3.2 `./scripts/check.sh`가 통과하는지 확인한다

## Workflow follow-up

- 변경을 보관하고 `feature_list.json`의 `feat-002`를 `done`으로 바꾼 뒤 `evidence`에 CI 실행 주소를 적는다.
- 병합한 뒤 `main` 푸시에서도 CI가 실행되는지 확인한다.
