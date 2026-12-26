# #11 요구사항 수정본 승인

[수정 요청 원문](background-requirements-approval.md)은 포트폴리오 승인 `90b4aaa2-4062-4635-8201-334b3518b2d9`로 확인했습니다. [개정 요구사항](requirements.md)과 [독립 재검토](reviews/review-03.md)를 확인해 주세요.

- 요구사항 R-04. 정상 종료와 실행 프로세스 부재가 확인되면 반복 중지에서 이미 중지 상태를 안내하고 기본 제거를 허용합니다. 실행 여부·소유가 불명확하거나 대상 교체·종료 실패가 관측되면 제거를 보류합니다.
- 요구사항 R-05. 이번에 시작한 프로세스의 준비 신호를 확인한 뒤 시작 성공을 반환합니다. 준비 전 종료, 다른 실행의 신호, 확인 기한 초과, 성공 반환 전에 관측한 종료를 실패 시나리오로 시험합니다.
- 독립 재검토에서 두 항목을 해결로 판정했습니다. 예약·로그아웃·부팅·절전 복귀는 후속 요구로 남습니다. 기존 Code Generation R-05와 제품·Ubuntu 실환경 검증은 별도 미결입니다.

**Stage:** Requirements Analysis
**Review outcome:** 2 findings marked fixed by the reviewer.

**Review artifact:** `aidlc/spaces/default/intents/261124-issue-11/inception/requirements-analysis/requirements.md`

| ID | Severity | Where | Status |
|---|---|---|---|
| R-01 | Major | requirements.md > FR1.1 및 Out of Scope | Accepted risk |
| R-02 | Major | requirements.md > Constraints 첫 번째 항목 | Accepted risk |
| R-03 | Minor | requirements.md > NFR11 및 Verification Depend... | Accepted risk |
| R-04 | Major | requirements.md > FR1.1 인수 조건 2–3 | Resolved (reviewer) |
| R-05 | Minor | requirements.md > FR1.1 인수 조건 1 | Resolved (reviewer) |

> R-01 Finding: ‘등록 실행을 중단한다’는 표현은 진행 중 작업을 강제 종료하는 것으로도 읽힌다. 승인된 F01 §5는 확인된 범위의 신규 예약 실행을 중단하고 진행 중 작업과 미확인 효과를 보존한다. 또한 ‘예약 실행 기능’의 제외 범위와 이슈에서 검증할 OS 등록·중단 경계가 선명하지 않다.

> R-01 Required action: F01 §5와 U2-S03을 연결하고 확인된 범위의 신규 실행 차단, 진행 중 작업과 미확인 효과 보존, 확인되지 않은 범위와 데이터 보존을 제거의 인수 기준으로 명시한다.

> R-02 Finding: 구현 범위의 핵심인 7개 모듈과 어댑터 경계가 U2-L01 참조로만 남아 있다. 빌드가 통과해도 공동 쓰기나 허용하지 않은 방향의 의존성이 추가되었는지 어떤 근거로 판정할지 명확하지 않다.

> R-02 Required action: U2-L01의 원 소유권과 모듈 간 의존 방향, 어댑터 경계를 패키지 또는 모듈 배치와 검증 증거에 대응시켜 확인한다는 인수 기준을 추가한다.

> R-03 Finding: 실제 호환성이 확인된 범위만 고정한다는 원칙은 있다. 후보별 호환 근거와 미확인 또는 실패 결과를 구분해 남기는 기준이 명시되어 있지 않다.

> R-03 Where: requirements.md > NFR11 및 Verification Dependencies

> R-03 Suggested change: U2-L02 후보 고정 표를 연결하여 이번 변경이 사용하는 후보별 버전, 호환 검증 환경·결과, 미고정 사유와 남은 검증을 추적하도록 명시한다.

> R-04 Finding: 반복 종료와 제거의 안전성은 요구하지만, 정상 종료 후 실행 중인 프로세스가 없음을 확인한 경우와 실행 여부 또는 소유권을 확인할 수 없는 경우의 사용자 결과가 구분되지 않는다. 중지를 먼저 수행한 정상 제거 경로의 합격 기준이 모호하다.

> R-04 Required action: 후속 스토리와 설계에 이미 중지된 경우의 재호출 결과 및 제거 허용 조건을 명시한다. 실행 여부나 소유권이 불명인 경우의 보류를 검증하고 두 경로를 각각 시험한다.

> R-05 Finding: 시작 CLI 반환 이후 생존 관측만 요구하므로 즉시 실패하는 프로세스도 관측 시점에 따라 시험을 통과할 수 있다.

> R-05 Suggested change: 사용자 스토리와 호스트 시험에서 일반 사용자로 실행한 현재 설치의 프로세스 시작 성공을 확인할 신호와 시작 직후 실패 대조 조건을 정한다.

> R-04 Reviewer note: FR1.1 인수 조건 2는 정상 종료와 실행 프로세스 부재를 함께 확인하면 반복 중지에서 이미 중지됐음을 안내하고 기본 제거를 허용한다. 실행 여부나 소유권이 불명확하거나 대상이 바뀌거나 종료에 실패하면 제거를 보류한다. 두 결과를 각각 시험하도록 명시했다.

> R-05 Reviewer note: FR1.1 인수 조건 1은 이번 시작 요청으로 실행한 프로세스의 준비 신호 확인을 성공 반환의 전제에 두고, 반환 뒤 같은 프로세스가 실행 중인지 시험한다. 신호 이전 종료, 이전 또는 다른 프로세스의 신호, 확인 기한 초과, 성공 반환 전에 관측한 종료를 각각 검증할 수 있다.

**Decision options:**
- **Approve** - continue; no findings are open.
- **Request Changes** - return to the listed artifacts so the required actions can be addressed.

## Q1. 개정 요구사항 수정본을 검토한 뒤 어떻게 진행할까요?

A. Approve — User Stories로 진행합니다.
B. Request Changes — 변경할 기준과 이유를 적어 주세요.

[Answer]: a.
