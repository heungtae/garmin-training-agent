# #11 한국어 CLI 화면 초안 승인

[화면 초안](mockups.md), [상호작용 명세](interaction-spec.md), [터미널 표시 규칙](design-system-mapping.md), [접근성 점검표](accessibility-checklist.md), [상호작용 설계의 확인 근거](refined-mockups-questions.md)를 검토해 주세요.

- 백그라운드 시작의 준비 신호와 실패, 중지·기본 제거의 영향 확인, 미시작 설치의 기본 제거와 상태 불명 시 보류를 터미널 텍스트로 나타냈습니다.
- 승인된 인수 기준 12개를 상호작용 명세에 연결했습니다. 명령 이름·준비 신호 방식·종료 코드와 실제 터미널 접근성은 후속 설계 및 검증에 남깁니다.
- [독립 검토](reviews/review-01.md)의 열린 경미 항목 R-01은 단독 중지에서 종료 대상 확인과 정상 종료 직후의 ‘중지 완료’를 보여 주는 화면 예시가 필요하다는 의견입니다.

**Stage:** Refined Mockups
**Review outcome:** Ready, with 1 minor point to weigh.

**Review artifact:** `aidlc/spaces/default/intents/261124-issue-11/inception/refined-mockups/mockups.md`

| ID | Severity | Where | Status |
|---|---|---|---|
| R-01 | Minor | mockups.md > US1.2 중지 및 기본 제거 | New |

> R-01 Finding: 제거 미리보기와 반복 중지의 ‘이미 중지됨’은 보이지만, 제거 없이 처음 중지하는 사용자가 종료 전 확인할 대상과 정상 종료 직후 볼 결과는 예시로 구분되지 않는다. AC1.2.1의 독립 중지 경로를 화면 예시만으로는 따라갈 수 없다.

> R-01 Suggested change: 단독 중지에서 현재 설치의 대상과 확인 방법을 먼저 보여 주고, 정상 종료 관측 후 ‘중지 완료’를 표시하는 예시를 추가한다. 반복 중지와 종료 실패의 출력은 각각 구별한다.

**Decision options:**
- **Approve** - continue.
- **Request Changes** - return to the listed artifacts so the required actions can be addressed.

Approve accepts the open review finding R-01 (제거 미리보기와 반복 중지의 ‘이미 중지됨’은 보이지만, 제거 없이 처음 중지하는 사용자가 종료 전 확인할 대상과 정상 종료 직후 볼...) as risk; you can also approve and ask for it to be fixed, or reject it as not applying, saying why.

## Q1. 한국어 CLI 화면 초안을 검토한 뒤 어떻게 진행할까요?

A. Approve — Domain Design으로 진행합니다. 열린 검토 항목에 적용할 조치가 있으면 함께 적어 주세요.
B. Request Changes — 변경할 화면이나 상호작용과 이유를 적어 주세요.

[Answer]:
