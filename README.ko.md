# winter-surfer

[English](README.md) | 한국어

Rust로 만드는 에이전트 프로젝트입니다. 기본 기능부터 하나씩 만들어 갑니다. 기능마다 [OpenSpec](https://github.com/Fission-AI/OpenSpec)으로 스펙을 먼저 합의하고 구현합니다. 에이전트 기능은 아직 없습니다.

## 준비

[Rust](https://rustup.rs)와 OpenSpec 2.4.2가 필요합니다. OpenSpec 독립 실행 파일에는 Node.js나 npm이 필요 없습니다.

```bash
curl -fsSL https://openspec.dev/cli/install.sh | OPENSPEC_VERSION=v2.4.2 sh
```

그다음 실행합니다.

```bash
./init.sh
```

필요한 도구가 있는지 확인하고 전체 검사를 실행합니다. 검사만 다시 하려면 `./scripts/check.sh`를 씁니다. `main`에 푸시하거나 PR을 올리면 GitHub Actions가 같은 `./scripts/check.sh`를 실행합니다.

## 개발 흐름

기능 하나를 OpenSpec 변경 하나로 만듭니다. 아래 순서에 나오는 `.agents/skills/`의 스킬은 코딩 에이전트에게 이름으로 요청합니다.

1. `feature_list.json`에서 다음 기능을 고릅니다. 아이디어를 먼저 정리하려면 `openspec-explore`를 씁니다.
2. `openspec-propose`에 만들 것을 설명합니다. 제안, 스펙, 설계, 작업 목록을 만듭니다.
3. `openspec/changes/<변경 이름>/`을 검토하고 승인합니다.
4. `openspec-apply-change`로 작업 목록대로 구현합니다.
5. `openspec-archive-change`로 변경을 보관하고 기준 스펙에 반영한 뒤, 기능을 `done`으로 바꾸고 증거를 남깁니다.

새로 쓰는 문서, 스펙, 코드 주석, 커밋 메시지, PR은 영어로 작성합니다.
