## Review

**Verdict:** NOT-READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-06T01:42:39Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Major | src/u1_exchange/plans.py > validate_disposition의 REPLACE 분기(219–231행) | WF6·BR6.3은 새 C05 완전본과 별도 승인 선언을 요구한다. 현재는 새 C05의 계보, 선언 및 영향 ID만 확인한다. 예상 운동 시간이 0인 합성 새 C05는 `validate_plan`에서 `DATA_INVALID`였으나, 같은 문서를 결합한 C07은 영향 대상과 `APPROVAL_PROFILE_UNQUALIFIED`를 반환했다. | 교체 C05에도 기간·시간대·세션·수치 등 완전본 의미 검사를 적용하고, 위반 시 C07 전체를 보류한다. 정상 개정과 0초 세션 교체의 대조 사례를 추가한다. | New |
| R-02 | Major | src/u1_exchange/projection.py > validate_projection의 공개 내용 검사(92–109행) | WF2 3항과 WF4 6항은 초기 C03·Detail의 자유 확장 전송을 금지한다. 정상 C03에 `extensions.x_note` 합성 문자열을 추가하고 해당 digest의 내용 분류 확인을 제공하자 구조와 투영 검사를 통과했다. 내용 분류가 확인되면 정책에 정의되지 않은 확장 경로로 내용을 보낼 수 있다. | C03과 Detail에서 전송이 금지된 자유 확장 내용을 명시적으로 보류한다. 현재 동의와 전체 문서 내용 분류 근거가 모두 있는 경우에도 확장을 거절하는 회귀 사례를 추가한다. | New |
| R-03 | Major | src/u1_exchange/analysis.py > _activity_groups의 활동 Metric 검사(115–120행) | BR2.2·FD08은 `computed`에 프로필·수식·원천 개정·단위·계산 근거와 수신 재계산을 요구한다. 활동 거리의 상태를 `computed`로 바꾸고 아무 계산 정보가 없는 합성 문자열을 근거로 넣어도 전체 분석이 `COMPLETE`와 `summary_verified=True`를 반환했다. 현재 활동의 계산 근거 대조는 pace/speed로 한정된다. | 계산을 지원하는 측정 필드에서 정해진 근거와 원천을 대조하고 정규형을 재계산한다. 해당 근거나 재계산을 확인할 수 없는 `computed` 값은 채택을 보류한다. | New |
| R-04 | Major | src/u1_exchange/analysis.py > _check_summary의 합계 상태 결정(141–151행) | BR3.6과 WF3 8항은 비공개 입력이 있으면 합계도 `withheld`로 요구한다. 거리 공개가 허용된 분석에서 실제 거리 슬롯을 `withheld`로 바꾸고 종목 합계를 `not_applicable`로 바꿔도 `summary_verified=True`를 반환했다. 집계에서 입력의 `withheld` 상태를 판정에 반영하지 않는다. | 합계의 상태 우선순위에 입력의 `withheld`를 반영한다. 비공개 입력이 섞일 때 합계가 `withheld`로 유지되고 오표기나 수치 공개가 거절되는 사례를 검증한다. | New |
| R-05 | Major | src/u1_exchange/plans.py > validate_receipt의 CALENDAR 집계(264–274행) | WF7 2–3항과 BR7.2는 확인된 일부 성공을 `PARTIAL`로, 대기·실패·미확인을 별도로 표현한다. 세션 하나가 전부 `PENDING`이고 확인된 성공 및 마지막 성공 시각이 없는 합성 C08도 `PARTIAL`로 통과했다. | `PARTIAL`은 확인된 성공 세션과 성공 이외 상태의 세션이 함께 있는 경우에만 허용한다. 전부 대기·전부 미확인·혼합 성공의 대조 사례를 추가한다. | New |

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| 지정 Python의 `-B -m unittest discover -s tests/u1_exchange -p 'test_*.py' -v` | PASS · `Ran 41 tests`, `OK` | 신규 합성 단위·통합 검사 재실행 |
| 지정 Python의 `-B -m unittest discover -s tests/u1 -p 'test_*.py' -v` | PASS · `Ran 18 tests`, `OK` | #8 기존 회귀 재실행 |
| 지정 Python의 `-B -m unittest discover -s tests/u1 -p check_preserved_contracts.py -v` | PASS · `Ran 5 tests`, `OK` | 고정 구조 사례 및 계약 보존 확인 |
| `git diff --exit-code 1d0205c8 -- spec/u1 tests/u1` | PASS · 종료 코드 0 | #8 기준의 추적 파일과 차이 없음 |
| `engine sensor-traceability --stage code-generation` | PASS · `pass=true`, `findings_count=0` | 연결 대상과 표의 구조 확인 |
| 지정 Python의 추가 합성 대조 | FAIL · 의미 위반 5개 채택 재현 | 확장·수치·합계가 통과했고, 무효 교체 계획 및 성공 없는 부분 결과가 수락됨 |

### Summary

신규·기존 테스트 64개와 #8 추적 파일 보존 검사는 통과했다. 추가 합성 대조에서 S02의 의미 판정 위반 다섯 건을 재현했으며 실제 서비스 연동과 승인 적격성은 후속 소비자 검증 범위다.
