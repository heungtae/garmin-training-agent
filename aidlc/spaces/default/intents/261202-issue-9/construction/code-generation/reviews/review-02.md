## Review

**Verdict:** NOT-READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-06T01:47:17Z
**Iteration:** 2
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Major | src/u1_exchange/plans.py > validate_disposition의 REPLACE 분기(219–231행) | WF6·BR6.3은 새 C05 완전본과 별도 승인 선언을 요구한다. 현재는 새 C05의 계보, 선언 및 영향 ID만 확인한다. 예상 운동 시간이 0인 합성 새 C05는 `validate_plan`에서 `DATA_INVALID`였으나, 같은 문서를 결합한 C07은 영향 대상과 `APPROVAL_PROFILE_UNQUALIFIED`를 반환했다. | 교체 C05에도 기간·시간대·세션·수치 등 완전본 의미 검사를 적용하고, 위반 시 C07 전체를 보류한다. 정상 개정과 0초 세션 교체의 대조 사례를 추가한다. | Resolved (reviewer) |
| R-02 | Major | src/u1_exchange/projection.py > validate_projection의 공개 내용 검사(92–109행) | WF2 3항과 WF4 6항은 초기 C03·Detail의 자유 확장 전송을 금지한다. 정상 C03에 `extensions.x_note` 합성 문자열을 추가하고 해당 digest의 내용 분류 확인을 제공하자 구조와 투영 검사를 통과했다. 내용 분류가 확인되면 정책에 정의되지 않은 확장 경로로 내용을 보낼 수 있다. | C03과 Detail에서 전송이 금지된 자유 확장 내용을 명시적으로 보류한다. 현재 동의와 전체 문서 내용 분류 근거가 모두 있는 경우에도 확장을 거절하는 회귀 사례를 추가한다. | Resolved (reviewer) |
| R-03 | Major | src/u1_exchange/analysis.py > _activity_groups의 활동 Metric 검사(115–120행) | BR2.2·FD08은 `computed`에 프로필·수식·원천 개정·단위·계산 근거와 수신 재계산을 요구한다. 활동 거리의 상태를 `computed`로 바꾸고 아무 계산 정보가 없는 합성 문자열을 근거로 넣어도 전체 분석이 `COMPLETE`와 `summary_verified=True`를 반환했다. 현재 활동의 계산 근거 대조는 pace/speed로 한정된다. | 계산을 지원하는 측정 필드에서 정해진 근거와 원천을 대조하고 정규형을 재계산한다. 해당 근거나 재계산을 확인할 수 없는 `computed` 값은 채택을 보류한다. | Resolved (reviewer) |
| R-04 | Major | src/u1_exchange/analysis.py > _check_summary의 합계 상태 결정(141–151행) | BR3.6과 WF3 8항은 비공개 입력이 있으면 합계도 `withheld`로 요구한다. 거리 공개가 허용된 분석에서 실제 거리 슬롯을 `withheld`로 바꾸고 종목 합계를 `not_applicable`로 바꿔도 `summary_verified=True`를 반환했다. 집계에서 입력의 `withheld` 상태를 판정에 반영하지 않는다. | 합계의 상태 우선순위에 입력의 `withheld`를 반영한다. 비공개 입력이 섞일 때 합계가 `withheld`로 유지되고 오표기나 수치 공개가 거절되는 사례를 검증한다. | Resolved (reviewer) |
| R-05 | Major | src/u1_exchange/plans.py > validate_receipt의 CALENDAR 집계(264–274행) | WF7 2–3항과 BR7.2는 확인된 일부 성공을 `PARTIAL`로, 대기·실패·미확인을 별도로 표현한다. 세션 하나가 전부 `PENDING`이고 확인된 성공 및 마지막 성공 시각이 없는 합성 C08도 `PARTIAL`로 통과했다. | `PARTIAL`은 확인된 성공 세션과 성공 이외 상태의 세션이 함께 있는 경우에만 허용한다. 전부 대기·전부 미확인·혼합 성공의 대조 사례를 추가한다. | Resolved (reviewer) |
| R-06 | Major | src/u1_exchange/plans.py > validate_disposition의 REPLACE 세션 대조(224–233행) | BR5.4·BR6.3에서 요구하는 새 세션 개정과 FR9.5의 영향 범위 대조가 교체 경로에서 빠진다. 합성 세션의 운동 시간만 바꾸고 같은 `sessionVersionId`를 유지하면 일반 개정은 `CONTENT_MISMATCH`지만, 동일한 새 C05를 사용하는 교체는 영향 대상과 `APPROVAL_PROFILE_UNQUALIFIED`를 반환했다. 교체본에 세션을 추가한 별도 사례에서도 기존 세션만 비교해 새 세션이 영향 대조에서 빠졌다. | 교체에도 기존 세션 개정 규칙을 적용한다. 추가·수정·삭제 세션을 모두 계산하고 추가 세션의 게시 범위와 기존 미래 관리 세션의 처분 범위를 각각 확인한다. 같은 세션 버전의 내용 변경과 요청 범위 밖 변경을 회귀 검증한다. | New |
| R-07 | Major | src/u1_exchange/plans.py > validate_receipt의 대상 버전 대조(250–255행) | WF7·CR12는 결과와 실제 대상 버전을 대조할 것을 요구한다. 합성 STORE 확인 근거와 `current_version`에 동일한 다른 논리 버전을 넣고 C05와 C08의 digest를 유지하자 `SUCCESS`를 반환했다. 현재 비교는 확인 근거의 버전과 호출 인자끼리만 비교한다. | 관련 C05의 `versionId`를 확인 근거 및 현재 논리 버전과 모두 대조한다. 원격 저장 버전이 별도로 필요하면 논리 버전과 별개로 결합하고, 실제 C05 버전과 어긋나는 STORE 결과를 보류한다. | New |
| R-08 | Major | src/u1_exchange/numeric_period.py > activity_in_period의 활동 시각 파싱(143–151행) | WF3 6–7항과 NFR6은 등록된 활동 시각의 오프셋과 기간을 대조할 것을 요구한다. UTC 기간의 합성 C03에 RFC 3339 소문자 `z`를 넣으면 등록 구조 검사를 통과하지만 의미 검증에서 `datetime.fromisoformat`의 `ValueError`가 그대로 전파된다. 지원 형식의 활동 한 건으로 분석 판정 전체가 중단된다. | 등록 형식이 허용하는 UTC 표기를 시간 계산에서 모두 지원하고 입력 문자열은 보존한다. 소문자 `z`와 대문자 `Z`가 동일한 기간 판정을 내리는지 검사하고, 해석할 수 없는 시각은 계약의 오류로 반환한다. | New |

> R-01 Reviewer note: `plans.py:220–229`에서 REPLACE의 새 C05에 완전본 검사와 별도 C06 대조를 적용한다. 정상 교체와 0초 세션 거절을 재실행했다.

> R-02 Reviewer note: `projection.py:40–42,94–110`에서 현재 동의와 내용 분류 근거가 있어도 C03의 자유 확장을 거절한다. Detail의 등록 구조 검사도 확장을 거절한다.

> R-03 Reviewer note: `analysis.py:115–124`에서 거리·시간·심박의 지원되지 않는 계산을 보류하고, 속도·페이스의 계산 근거와 정규형 대조를 실행한다.

> R-04 Reviewer note: `analysis.py:145–155`에서 비공개 입력이 있는 합계에 `withheld`를 적용한다. 숫자와 `not_applicable`은 거절하고 `withheld`는 통과했다.

> R-05 Reviewer note: `plans.py:268–277`에서 Calendar의 `PARTIAL`은 확인된 성공과 다른 결과가 함께 있을 때만 통과한다. 전부 대기·전부 미확인은 거절했다.

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| 고정 Python `-B -m unittest discover -s tests/u1_exchange -p 'test_*.py' -v` | `Ran 42 tests`, `OK` | 신규 단위·통합 테스트와 이전 지적 5건의 회귀 사례 통과 |
| 고정 Python `-B -m unittest discover -s tests/u1 -p 'test_*.py' -v` | `Ran 18 tests`, `OK` | #8 기존 구조·레지스트리 검사 통과 |
| 고정 Python `-B -m unittest discover -s tests/u1 -p check_preserved_contracts.py -v` | `Ran 5 tests`, `OK` | 고정 계약과 사례 보존 확인 |
| `git diff --exit-code 1d0205c8 -- spec/u1 tests/u1` | 종료 코드 0 | #8 기준 추적 파일 차이 없음 |
| 읽기 전용 `sensor-traceability --stage code-generation` | `pass: true`, `findings_count: 0` | 추적표와 파일 경로 일치 |
| 고정 Python의 추가 합성 대조 | REPLACE 개정 누락, STORE 버전 불일치의 `SUCCESS`, 등록 활동 시각의 `ValueError` 재현 | 새 지적 3건의 로컬 동작 확인 |

### Summary

이전 지적 5건은 수정되었고 신규 42개, 기존 18개, 계약 보존 5개 테스트가 모두 통과했다. 교체 세션 개정과 영향 범위, 수신 결과의 대상 버전, 등록 활동 시각 처리에서 새로 재현된 문제 3건이 남았다.
