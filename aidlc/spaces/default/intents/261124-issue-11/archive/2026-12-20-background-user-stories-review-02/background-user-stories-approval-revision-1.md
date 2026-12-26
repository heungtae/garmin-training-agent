# #11 사용자 스토리 수정본 승인

[수정 요청 원문](background-user-stories-approval.md)의 답변은 `B`입니다. 사람 승인 `1a95b7f5-9fee-45a4-8884-1524e4bedcdd`에 따라 [스토리](stories.md)의 AC1.2.5를 개정하고 AC1.2.6을 추가했습니다. 시작 이력이 없고 실행 프로세스 부재가 확인되면 기본 제거를 허용합니다. 시작 이력이나 현재 실행 상태를 확인할 수 없을 때는 각각 따로 시험하고, 제거를 보류하며 프로세스·설치 파일·기존 데이터를 보존하도록 했습니다.

[독립 재검토](reviews/review-03.md)에서 R-04를 해결로 판정했습니다. 새 경미 항목 R-05는 US1.2의 공통 시험 전제와 미시작 제거 사례 사이의 충돌입니다. 중지 시험에는 시작한 설치를 사용하고, 제거 시험에는 각 인수 기준에 맞는 설치 상태를 사용하도록 전제를 구분하는 것이 검토 의견입니다.

**Stage:** User Stories
**Review outcome:** Ready, with 1 minor point to weigh.

**Review artifact:** `aidlc/spaces/default/intents/261124-issue-11/inception/user-stories/stories.md`

| ID | Severity | Where | Status |
|---|---|---|---|
| R-01 | Major | stories.md > US1.2, AC1.2.1–AC1.2.2 | Accepted risk |
| R-02 | Major | stories.md > US1.1, AC1.1.3 및 US1.2, AC1.2.2–... | Accepted risk |
| R-03 | Minor | stories.md > US1.1, AC1.1.1 | Resolved (reviewer) |
| R-04 | Minor | stories.md > AC1.2.1 및 AC1.2.5 | Resolved (reviewer) |
| R-05 | Minor | stories.md > US1.2 시험 전제 및 AC1.2.6 | New |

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

> R-04 Reviewer note: AC1.2.6은 미시작 이력과 실행 프로세스 부재를 모두 확인하면 기본 제거가 완료되고 데이터가 보존된다고 명시한다. 시작 이력 확인 불가와 현재 실행 상태 확인 불가를 각각 재현해 제거 보류와 무변경을 검증한다. AC1.2.5는 이 결과를 경합과 재시도에도 적용한다.

**Decision options:**
- **Approve** - continue.
- **Request Changes** - return to the listed artifacts so the required actions can be addressed.

Approve accepts the open review finding R-05 (US1.2의 공통 시험 전제는 이미 시작한 설치를 요구하지만 AC1.2.6의 기본 제거 시험은 한 번도 시작하지 않은 설치가 필요하다....) as risk; you can also approve and ask for it to be fixed, or reject it as not applying, saying why.

## Q1. 사용자 스토리 수정본을 검토한 뒤 어떻게 진행할까요?

A. Approve — Refined Mockups로 진행합니다. 열린 검토 항목에 적용할 조치가 있으면 함께 적어 주세요.
B. Request Changes — 변경할 스토리나 인수 기준과 이유를 적어 주세요.

[Answer]: B
