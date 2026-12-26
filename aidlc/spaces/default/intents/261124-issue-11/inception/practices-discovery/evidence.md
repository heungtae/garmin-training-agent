# 개발 관행 조사 근거

## 조사 근거

| 근거 | 관찰 |
| --- | --- |
| `git status --short --branch`, `git log -6` | 배정 브랜치 `feat/issue-11`은 `origin/main`을 추적하고, 기준 HEAD는 #8 PR #35의 병합 커밋 `1d0205c8b408a1ea298a19465e70320d87885157`입니다. 이 커밋은 GitHub 병합 커밋이므로 #11의 최종 병합 방식을 추정하는 증거로 사용하지 않습니다. |
| `AGENTS.md`, #11 배정문 | 작업 언어, 데이터 제약, 승인 설계·U1 계약 보존, 개별 PR, 머지와 종료 보류, Ubuntu 검증 범위를 확인했습니다. |
| `aidlc/spaces/default/codekb/garmin-training-agent/` | 기준에는 JSON Schema와 Python 독립 검증이 있습니다. Rust/Cargo 빌드와 Ubuntu 설치 자동화는 #11 작업 범위입니다. |
| `git ls-files '.github/workflows/*' 'Cargo*'` | 해당 경로에 추적 파일이 없습니다. CI 실행, 배포 환경, Rust 형식 및 린트 정책을 입증할 저장소 설정을 여기서 확인할 수 없습니다. |
| `aidlc/spaces/default/intents/261122-issue-8/inception/practices-discovery/team-practices.md` | #8의 테스트 우선, 개별 PR, 선택 언어의 기본 포매터를 확인했습니다. #8에 적용한 테스트 순서와 종단 간 확인 방식은 #11의 새로운 선택을 대신하지 않습니다. |

## 인터뷰 결정

| 질문 | 답변 | 반영 내용 |
| --- | --- | --- |
| Q1 | B | 범위 전체를 구현한 뒤 흐름을 확인한다 |
| Q2 | A | 실패 테스트를 먼저 작성한다 |
| Q3 | A | 이슈에서 추가하거나 수정하는 Rust 코드에 포매터와 린트를 적용한다 |

이 단계에서는 릴리스 엔지니어가 저장소 자료를 정적으로 조사하고 인터뷰에서 결정한 관행을 정리했습니다. 실제 Ubuntu 검증, 제품 테스트 및 린트 실행 결과는 후속 단계에서 기록합니다.
