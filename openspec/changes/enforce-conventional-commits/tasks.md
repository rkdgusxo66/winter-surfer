# Tasks

## 1. 커밋 메시지 검사

- [x] 1.1 `scripts/check-commits.sh`를 추가하고, `tests/commits.rs`에서 가짜 `cog`로 범위와 제목 전달, 커밋과 제목 각각의 실패, 제목의 셸 문법이 실행되지 않는 것을 확인한다
- [x] 1.2 실제 `cog`와 임시 Git 저장소로 `commit-convention` 스펙의 메시지, 타입, 커밋 범위 Scenario를 확인하는 `#[ignore]` 테스트를 추가하고 `cargo test --test commits -- --ignored`로 통과를 확인한다
- [x] 1.3 `.github/workflows/commits.yml`을 추가하고, 실행 조건, 읽기 권한, 체크섬 확인, 제목을 환경 변수로 넘기는 것을 `tests/commits.rs`로 확인한다

## 2. 스킬과 문서

- [x] 2.1 `git-commit` 스킬과 라이선스를 추가하고 `skills-lock.json`에 출처를 적은 뒤, 원본과 내용이 같은지 비교한다
- [x] 2.2 `CLAUDE.md`와 두 README에 커밋 형식, 타입, PR 흐름, 스킬 출처를 적고, 형식과 11개 타입이 세 문서에 있는지와 스킬 파일이 있는지를 `tests/commits.rs`로 확인한다

## 3. 통합 확인

- [x] 3.1 `./scripts/check.sh`가 통과하는지 확인한다
- [ ] 3.2 사용자의 허락을 받아 푸시하고 PR을 연 뒤, 두 검사가 통과하는지 확인한다. PR 제목을 잠시 잘못된 형식으로 바꿔 실패하고, 되돌리면 새 커밋 없이 통과하는지도 확인한다
- [ ] 3.3 `main` 규칙 세트를 켜고 `gh api repos/rkdgusxo66/winter-surfer/rules/branches/main`과 규칙 세트 조회로 `main-protection` 스펙의 설정을 확인한다. 권한이 없으면 사용자에게 설정 방법을 전달하고, 켠 뒤에 확인한다

## Workflow follow-up

- 같은 PR에서 변경을 보관하고 `feature_list.json`의 `feat-003`을 `done`으로 바꾼 뒤 `evidence`를 적는다. 보관한 뒤 `./scripts/check.sh`를 다시 실행한다.
- 병합하기 전에 GitHub 이메일 비공개 설정을 사용자에게 확인한다.
