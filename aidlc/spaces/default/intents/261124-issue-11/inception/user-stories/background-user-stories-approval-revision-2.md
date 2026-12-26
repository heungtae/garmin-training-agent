# #11 사용자 스토리 2차 수정본 승인

[수정 요청 원문](background-user-stories-approval-revision-1.md)의 답변 `B`는 포트폴리오 승인 `bb8bff11-b077-4d9f-bc1e-9a657beb1202`로 확인했습니다.

[US1.2](stories.md#us12--백그라운드-중지제거데이터-보존)는 중지 시험에 시작한 인스턴스를 사용하고, 제거 시험에는 각 인수 기준이 지정한 설치 상태를 사용합니다. AC1.2.6의 기본 제거 성공 사례는 한 번도 시작하지 않았고 현재 실행 프로세스가 없음을 확인한 설치를 사용합니다. 이력이나 현재 상태를 확인할 수 없는 보류 사례는 별도 시험으로 유지합니다.

[독립 재검토](reviews/review-04.md)는 R-05를 해결로 판정했습니다. 새 지적은 없습니다. 문서 추적 검사는 통과했고, 실제 제품 실행과 Ubuntu 환경 검증은 후속 단계에 남아 있습니다.

**Stage:** User Stories
**Review outcome:** 1 finding marked fixed by the reviewer.

**Review artifact:** `aidlc/spaces/default/intents/261124-issue-11/inception/user-stories/stories.md`

| ID | Severity | Where | Status |
|---|---|---|---|
| R-01 | Major | stories.md > US1.2, AC1.2.1–AC1.2.2 | Accepted risk |
| R-02 | Major | stories.md > US1.1, AC1.1.3 및 US1.2, AC1.2.2–... | Accepted risk |
| R-03 | Minor | stories.md > US1.1, AC1.1.1 | Resolved (reviewer) |
| R-04 | Minor | stories.md > AC1.2.1 및 AC1.2.5 | Resolved (reviewer) |
| R-05 | Minor | stories.md > US1.2 시험 전제 및 AC1.2.6 | Resolved (reviewer) |

> R-01 Finding: 확인된 범위를 전제하고 제거 결과는 검증하지만, FR1.1이 요구하는 변경 전 영향 표시와 승인 취소 또는 범위 불일치 시 무변경을 검증하지 않는다. P1이 기대하는 별도 삭제 확인도 기본 제거에서 삭제하지 않는 경우로만 표현되어 있다.

> R-01 Required action: 제거 전에 중단할 실행과 보존할 자료를 보여 주고, 사용자가 취소하거나 다른 범위를 확인하면 실행 상태와 자료가 그대로인지 확인한다. 별도 삭제 요청에 대해 같은 범위의 영향 확인을 요구하는 경계를 명시한다.

> R-02 Finding: 중복·재시도·중단·상태 충돌은 언급하지만, NFR5의 저장 실패가 설치·초기화 또는 제거 도중 발생했을 때 기존 유효 상태와 등록이 어떻게 관측되는지 시험 조건에 없다.

> R-02 Where: stories.md > US1.1, AC1.1.3 및 US1.2, AC1.2.2–AC1.2.3

> R-02 Required action: 저장 실패를 유발했을 때 기존 유효 데이터가 보존되고 부분 등록을 완료로 표시하지 않으며, 재시도 후 중복 등록이 생기지 않는지 확인한다.

> R-03 Finding: ‘실행되고 결과를 확인할 수 있다’는 문구만으로는 도움말을 출력하는 경우와 초기화 후 정상 진입을 구분하기 어렵다.

> R-03 Suggested change: 설치한 CLI의 실행 결과로 확인할 한국어 상태 또는 종료 결과를 명시한다.

> R-04 Finding: 정상 중지 후 제거와 상태 불명으로 인한 보류는 검증할 수 있다. 한 번도 시작하지 않은 설치를 제거하는 경우에는 정상 종료 이력이 없으므로 어떤 관측으로 제거 가능 여부를 판정하는지 시험 기준이 비어 있다.

> R-04 Suggested change: 설치 이후 시작 이력이 없고 이 설치에서 실행 중인 프로세스가 없음을 확인한 경우의 기본 제거 결과를 명시한다. 실행 이력이나 현재 상태를 확인할 수 없는 경우의 보류와 별도로 시험한다.

> R-05 Finding: US1.2의 공통 시험 전제는 이미 시작한 설치를 요구하지만 AC1.2.6의 기본 제거 시험은 한 번도 시작하지 않은 설치가 필요하다. 공통 시험 전제를 적용하면 해당 사례를 재현할 수 없다.

> R-05 Suggested change: 시작한 인스턴스는 중지 시험의 전제로 두고, 제거 시험은 각 인수 기준에서 요구하는 설치 상태를 사용한다고 명시한다.

> R-03 Earlier decision: Accepted risk

> R-05 Reviewer note: US1.2는 중지 시험에 시작한 인스턴스나 동일 실행 상태를 사용하고, 제거 시험에는 각 인수 기준이 지정한 설치 상태를 사용한다. AC1.2.6에서는 미시작 이력과 실행 프로세스 부재를 모두 확인한 설치를 기본 제거 성공 시험에 사용한다. 시작 이력 또는 현재 실행 상태를 확인할 수 없는 경우는 제거 보류와 무변경을 검증하는 별도 사례다.

**Decision options:**
- **Approve** - continue; no findings are open.
- **Request Changes** - return to the listed artifacts so the required actions can be addressed.

## Q1. 사용자 스토리 2차 수정본을 검토한 뒤 어떻게 진행할까요?

A. Approve — Refined Mockups로 진행합니다.
B. Request Changes — 변경할 스토리나 인수 기준과 이유를 적어 주세요.

한 번 더 수정하면 ‘Accept as-is’ 선택지가 추가됩니다.

[Answer]: A
