# Code Generation 수정본 검토

**Stage:** Code Generation
**Review outcome:** 2 findings marked fixed by the reviewer.

**Review artifact:** `aidlc/spaces/default/intents/261202-issue-9/construction/code-generation/code-generation-plan.md`

| ID | Severity | Where | Status |
|---|---|---|---|
| R-01 | Major | plans.py > validate_disposition의 REPLACE 분기(2... | Resolved (reviewer) |
| R-02 | Major | projection.py > validate_projection의 공개 내용 검사... | Resolved (reviewer) |
| R-03 | Major | analysis.py > _activity_groups의 활동 Metric 검사(... | Resolved (reviewer) |
| R-04 | Major | analysis.py > _check_summary의 합계 상태 결정(141–151행) | Resolved (reviewer) |
| R-05 | Major | plans.py > validate_receipt의 CALENDAR 집계(264–... | Resolved (reviewer) |
| R-06 | Major | plans.py > validate_disposition의 REPLACE 세션 대... | Resolved (reviewer) |
| R-07 | Major | plans.py > validate_receipt의 대상 버전 대조(250–255행) | Resolved (reviewer) |
| R-08 | Major | numeric_period.py > activity_in_period의 활동 시각... | Resolved (reviewer) |
| R-09 | Major | plans.py > validate_receipt의 CALENDAR 결과와 대상... | Resolved (reviewer) |
| R-10 | Major | numeric_period.py > plan_local_time의 UTC 변환(1... | Resolved (reviewer) |
| R-11 | Minor | plans.py > validate_receipt의 CALENDAR 부분 성공 시... | Resolved (reviewer) |
| R-12 | Major | plans.py > validate_receipt의 C07 대상 버전 대조, 28... | Resolved (reviewer) |
| R-13 | Major | plans.py > validate_receipt의 CALENDAR 부분 성공 대... | Resolved (reviewer) |
| R-14 | Major | plans.py > validate_receipt의 C05 CALENDAR 작업... | Resolved (reviewer) |
| R-15 | Major | plans.py > ResultEvidence 및 validate_receipt의... | Resolved (reviewer) |
| R-16 | Major | plans.py > validate_receipt의 C07 CALENDAR 원격... | Resolved (reviewer) |
| R-17 | Major | plans.py > validate_receipt의 CALENDAR 대상 계약 선... | Resolved (reviewer) |

> R-01 Finding: WF6·BR6.3은 새 C05 완전본과 별도 승인 선언을 요구한다. 현재는 새 C05의 계보, 선언 및 영향 ID만 확인한다. 예상 운동 시간이 0인 합성 새 C05는 `validate_plan`에서 `DATA_INVALID`였으나, 같은 문서를 결합한 C07은 영향 대상과 `APPROVAL_PROFILE_UNQUALIFIED`를 반환했다.

> R-01 Where: plans.py > validate_disposition의 REPLACE 분기(219–231행)

> R-01 Required action: 교체 C05에도 기간·시간대·세션·수치 등 완전본 의미 검사를 적용하고, 위반 시 C07 전체를 보류한다. 정상 개정과 0초 세션 교체의 대조 사례를 추가한다.

> R-02 Finding: WF2 3항과 WF4 6항은 초기 C03·Detail의 자유 확장 전송을 금지한다. 정상 C03에 `extensions.x_note` 합성 문자열을 추가하고 해당 digest의 내용 분류 확인을 제공하자 구조와 투영 검사를 통과했다. 내용 분류가 확인되면 정책에 정의되지 않은 확장 경로로 내용을 보낼 수 있다.

> R-02 Where: projection.py > validate_projection의 공개 내용 검사(92–109행)

> R-02 Required action: C03과 Detail에서 전송이 금지된 자유 확장 내용을 명시적으로 보류한다. 현재 동의와 전체 문서 내용 분류 근거가 모두 있는 경우에도 확장을 거절하는 회귀 사례를 추가한다.

> R-03 Finding: BR2.2·FD08은 `computed`에 프로필·수식·원천 개정·단위·계산 근거와 수신 재계산을 요구한다. 활동 거리의 상태를 `computed`로 바꾸고 아무 계산 정보가 없는 합성 문자열을 근거로 넣어도 전체 분석이 `COMPLETE`와 `summary_verified=True`를 반환했다. 현재 활동의 계산 근거 대조는 pace/speed로 한정된다.

> R-03 Where: analysis.py > _activity_groups의 활동 Metric 검사(115–120행)

> R-03 Required action: 계산을 지원하는 측정 필드에서 정해진 근거와 원천을 대조하고 정규형을 재계산한다. 해당 근거나 재계산을 확인할 수 없는 `computed` 값은 채택을 보류한다.

> R-04 Finding: BR3.6과 WF3 8항은 비공개 입력이 있으면 합계도 `withheld`로 요구한다. 거리 공개가 허용된 분석에서 실제 거리 슬롯을 `withheld`로 바꾸고 종목 합계를 `not_applicable`로 바꿔도 `summary_verified=True`를 반환했다. 집계에서 입력의 `withheld` 상태를 판정에 반영하지 않는다.

> R-04 Required action: 합계의 상태 우선순위에 입력의 `withheld`를 반영한다. 비공개 입력이 섞일 때 합계가 `withheld`로 유지되고 오표기나 수치 공개가 거절되는 사례를 검증한다.

> R-05 Finding: WF7 2–3항과 BR7.2는 확인된 일부 성공을 `PARTIAL`로, 대기·실패·미확인을 별도로 표현한다. 세션 하나가 전부 `PENDING`이고 확인된 성공 및 마지막 성공 시각이 없는 합성 C08도 `PARTIAL`로 통과했다.

> R-05 Where: plans.py > validate_receipt의 CALENDAR 집계(264–274행)

> R-05 Required action: `PARTIAL`은 확인된 성공 세션과 성공 이외 상태의 세션이 함께 있는 경우에만 허용한다. 전부 대기·전부 미확인·혼합 성공의 대조 사례를 추가한다.

> R-06 Finding: BR5.4·BR6.3에서 요구하는 새 세션 개정과 FR9.5의 영향 범위 대조가 교체 경로에서 빠진다. 합성 세션의 운동 시간만 바꾸고 같은 `sessionVersionId`를 유지하면 일반 개정은 `CONTENT_MISMATCH`지만, 동일한 새 C05를 사용하는 교체는 영향 대상과 `APPROVAL_PROFILE_UNQUALIFIED`를 반환했다. 교체본에 세션을 추가한 별도 사례에서도 기존 세션만 비교해 새 세션이 영향 대조에서 빠졌다.

> R-06 Where: plans.py > validate_disposition의 REPLACE 세션 대조(224–233행)

> R-06 Required action: 교체에도 기존 세션 개정 규칙을 적용한다. 추가·수정·삭제 세션을 모두 계산하고 추가 세션의 게시 범위와 기존 미래 관리 세션의 처분 범위를 각각 확인한다. 같은 세션 버전의 내용 변경과 요청 범위 밖 변경을 회귀 검증한다.

> R-07 Finding: WF7·CR12는 결과와 실제 대상 버전을 대조할 것을 요구한다. 합성 STORE 확인 근거와 `current_version`에 동일한 다른 논리 버전을 넣고 C05와 C08의 digest를 유지하자 `SUCCESS`를 반환했다. 현재 비교는 확인 근거의 버전과 호출 인자끼리만 비교한다.

> R-07 Required action: 관련 C05의 `versionId`를 확인 근거 및 현재 논리 버전과 모두 대조한다. 원격 저장 버전이 별도로 필요하면 논리 버전과 별개로 결합하고, 실제 C05 버전과 어긋나는 STORE 결과를 보류한다.

> R-08 Finding: WF3 6–7항과 NFR6은 등록된 활동 시각의 오프셋과 기간을 대조할 것을 요구한다. UTC 기간의 합성 C03에 RFC 3339 소문자 `z`를 넣으면 등록 구조 검사를 통과하지만 의미 검증에서 `datetime.fromisoformat`의 `ValueError`가 그대로 전파된다. 지원 형식의 활동 한 건으로 분석 판정 전체가 중단된다.

> R-08 Where: numeric_period.py > activity_in_period의 활동 시각 파싱(143–151행)

> R-08 Required action: 등록 형식이 허용하는 UTC 표기를 시간 계산에서 모두 지원하고 입력 문자열은 보존한다. 소문자 `z`와 대문자 `Z`가 동일한 기간 판정을 내리는지 검사하고, 해석할 수 없는 시각은 계약의 오류로 반환한다.

> R-09 Finding: WF7 1–2항과 FR9.5는 확인 결과에 정확한 대상 세션을 연결한다. C05의 정확한 digest와 버전을 사용하면서 그 C05에 없는 단일 세션을 C08과 확인 근거에 동일하게 넣으면 `SUCCESS`를 반환한다. 미래 세션의 결과를 다른 세션에 귀속할 수 있다.

> R-09 Where: plans.py > validate_receipt의 CALENDAR 결과와 대상 세션 대조(288–299행)

> R-09 Required action: C05를 대상으로 하는 결과는 확인 대상과 결과의 세션이 C05에 속하는지 확인한다. 처분 결과의 세션은 확인된 처분 영향 범위와 대조한다. 대상에 없는 세션을 결과와 근거가 함께 주장하는 회귀 사례를 추가한다.

> R-10 Finding: WF5 3항은 단일 현지 시각으로 해석할 수 없는 계획 전체를 보류한다. 합성 C05의 기간을 `0001-01-01`부터 `0001-01-02`까지로 두고 서울 시각 07:00인 세션을 첫날에 배치하면 등록 구조 검사를 통과한다. 의미 검사에서 UTC 환산이 표현 가능한 날짜 범위를 벗어나 `OverflowError`가 호출자에게 전파된다.

> R-10 Where: numeric_period.py > plan_local_time의 UTC 변환(177–185행)

> R-10 Required action: 현지 시각을 UTC로 환산하거나 다시 현지 시각과 대조할 수 없을 때 `DATA_INVALID`와 `sessions.localTime`을 반환한다. 구조가 유효한 C05의 날짜 경계에서 오류가 그대로 전파되지 않는지 검증한다.

> R-11 Finding: WF7 3항에서 확인된 세션 결과와 마지막 성공 시각을 보존하도록 한다. 실제 대상 계획에 있는 두 세션 중 하나만 성공으로 확인된 합성 C08은 `lastSuccessfulAt=null`이어도 `PARTIAL`을 반환했다.

> R-11 Where: plans.py > validate_receipt의 CALENDAR 부분 성공 시각(282–299행)

> R-11 Suggested change: 확인된 성공 세션을 포함하는 부분 성공에 마지막 성공 시각을 요구하는 사례를 추가한다.

> R-12 Finding: CR12와 BR7.3에 따라 확인 결과는 원 대상 버전에 연결되어야 한다. 처분 대상 두 개가 모두 확인된 합성 C07에서 digest와 세션을 유지하고 확인 근거의 논리 버전과 `current_version`만 함께 다른 값으로 바꿔도 `SUCCESS`였다. C07의 `expectedVersionId`와는 비교하지 않는다.

> R-12 Where: plans.py > validate_receipt의 C07 대상 버전 대조, 283–290행

> R-12 Required action: 처분 결과의 확인 근거를 원 C07이 가리키는 계획 논리 버전에 결합하고 일치 여부를 검증한다. 원 처분 대상 버전과 이후의 현행 버전을 모두 다루는 경우 각각의 역할을 구분한다.

> R-13 Finding: WF7 1–3항·BR7.1·CR12는 확인된 결과를 정확한 대상 내용에 연결한다. 확인된 성공과 대기가 하나씩 있고 마지막 성공 시각도 있는 합성 `PARTIAL` C08에서 `targetDigest`를 `null`로 바꿔도 `PARTIAL`이었다. 성공이 확인된 세션 결과를 담은 C08 자체에서 어떤 버전의 내용에 그 결과가 속하는지 연결이 끊긴다.

> R-13 Where: plans.py > validate_receipt의 CALENDAR 부분 성공 대상 결합, 288–301행과 315–325행

> R-13 Required action: 확인된 성공 세션을 하나 이상 담은 `PARTIAL`에도 같은 대상 digest를 요구한다. 확인 근거와 호출 대상의 digest가 일치하더라도 C08의 digest가 없으면 보류하는 대조 사례를 추가한다.

> R-14 Finding: 두 정상 세션이 모두 게시 대상인 합성 C05에서 결과와 확인 근거에 성공한 한 세션만 담았을 때 SUCCESS였다. WF7 2항과 CR12는 작업의 대상 세션 전부를 확인해야 전체 성공을 허용한다. C05 분기는 세션이 계획에 있는지만 검사하며, 원 게시 작업의 전체 대상 집합과 대조할 수 없다.

> R-14 Where: plans.py > validate_receipt의 C05 CALENDAR 작업 범위 대조(321–324행, 337–345행)

> R-14 Required action: 계획 digest와 workId로 식별되는 원 게시 작업의 대상 세션 집합을 공급받아 결과 및 확인 근거와 대조한다. 두 게시 대상 중 하나를 누락하면 전체 성공을 보류하고, 작업이 원래 한 세션을 대상으로 했으면 성공을 허용하는 사례를 추가한다.

> R-15 Finding: BR7.3은 재처리 전에 원 세션과 원격 연결을 확인하도록 한다. 동일한 확인 근거에서 정상 C05의 두 성공 세션이 가진 remoteReference를 서로 바꿔도 SUCCESS였다. 결과를 읽는 소비자는 값을 확인된 원격 연결로 취급할 수 있지만, 현재 근거는 세션 ID만 제공한다.

> R-15 Where: plans.py > ResultEvidence 및 validate_receipt의 CALENDAR 원격 연결 대조(281–291행, 337–345행)

> R-15 Required action: 원격 연결을 포함한 확인 근거에서는 세션별 remoteReference를 대조한다. 두 정상 세션의 원격 연결을 뒤바꾼 결과가 보류되는지 확인한다.

> R-16 Finding: BR7.3은 취소 부분 실패 및 재처리에서 원 세션의 원격 연결을 확인하도록 한다. 정상 처분 범위와 원 버전을 가진 C07의 확인 근거에 세션별 원격 참조를 넣고 C08의 두 참조만 맞바꾸자 ALL_FUTURE와 SELECTED_FUTURE 모두 SUCCESS였다. C07의 세션 범위는 확인하지만 세션별 원격 참조는 C05 경로에서만 대조한다.

> R-16 Where: plans.py > validate_receipt의 C07 CALENDAR 원격 연결 대조(356–373행)

> R-16 Required action: C07 CALENDAR 결과가 원격 참조를 제시하면 같은 처분 작업의 세션별 확인 근거와 대조한다. 두 참조를 맞바꾼 결과가 보류되고 원 참조가 일치하는 결과가 유지되는 사례를 검증한다.

> R-17 Finding: 정상 C04 정책의 digest를 C08과 확인 근거에 제공하면 두 임의 세션을 포함한 CALENDAR 결과가 SUCCESS였다. C05 게시와 C07 처분 중 어느 쪽의 세션 집합이나 논리 버전도 확인하지 않은 상태다. WF7 1–2항과 CR12는 정확한 작업 대상과 전 대상 세션의 확인을 요구한다.

> R-17 Where: plans.py > validate_receipt의 CALENDAR 대상 계약 선택(327–340행, 352–373행)

> R-17 Required action: CALENDAR의 확인 결과를 C05 게시 또는 C07 처분 대상에 연결하도록 검사한다. C04가 같은 사용자와 digest를 갖더라도 CALENDAR의 대상이 될 수 없음을 회귀 검증한다.

> R-16 Reviewer note: `src/u1_exchange/plans.py:314` 및 `:373`에서 C05·C07 Calendar 결과 모두 같은 세션별 원격 참조 검사를 적용한다. C07의 `SELECTED_FUTURE`와 `ALL_FUTURE` 모두 올바른 참조는 `SUCCESS`, 참조 교환은 `REMOTE_CONFLICT`, 참조 확인 근거 누락은 `OUTCOME_UNKNOWN`이었다.

> R-17 Reviewer note: `src/u1_exchange/plans.py:331`에서 Calendar 결과를 C05·C07 대상으로 제한한다. C08과 확인 근거에 같은 C04 정책 digest를 전달한 합성 결과는 `DATA_INVALID`였다.

**Decision options:**
- **Approve** - continue; no findings are open.
- **Request Changes** - return to the listed artifacts so the required actions can be addressed.

[Answer]:
