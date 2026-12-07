# #9 S02 코드 생성 결과

## Files created/modified

| 구현 파일 | 확인한 흐름 | 검증 파일 |
| --- | --- | --- |
| `src/u1_exchange/documents.py` | WF1–2의 바이트·깊이 제한, 엄격한 JSON, 고정 registry, 릴리스 전체 fixture 대조, RFC 8785 JCS SHA-256 | `test_documents.py`, `test_exchange_integration.py` |
| `src/u1_exchange/numeric_period.py` | WF2–3·5의 GTA-NUMERIC-1 재계산, 기간·오프셋·DST | `test_numeric_period.py` |
| `src/u1_exchange/analysis.py` | WF3의 root·Detail 계보, 정렬, 실패 구간, 원천/전달 판정, 종목별 합계 | `test_analysis.py` |
| `src/u1_exchange/projection.py` | WF4의 신뢰된 저장소/독자 경로, C04 grant, 최소 공개, withheld, 내용 분류 근거 | `test_projection.py` |
| `src/u1_exchange/plans.py` | WF5–7의 계획 불변식, C06 전체 내용 대조, 합성 개정 보류·이전본 보존, C07 미래 범위, C08 단계별 결과 | `test_plans.py` |

테스트는 `tests/u1_exchange/`에 둔다. 같은 위치의 `requirements.txt`는 #8의 버전 제약을 재사용하고 `rfc8785==0.1.4`를 고정한다. 승인 계획의 완료 표시와 `traceability.json`을 갱신했다.

## Key implementation decisions

- 호출자는 입력 한도·시간대 근거·합성 읽기 결과를 제공한다. 검증 중 원격 리소스나 미등록 스키마를 조회하지 않는다. 검증한 문서의 공개 객체 뷰를 수정해도 보관한 내용과 digest는 함께 유지된다.
- 미도착·읽기 실패·미확인 버전·다른 digest는 반열린 조각 인덱스 범위와 `SOURCE_INCOMPLETE` / `PARTIAL`을 반환한다. 구조와 계보 모순은 `DATA_INVALID`다. 활동 시각 정렬은 UTC와 원 소수부 정밀도를 사용하며 원 오프셋은 입력에 보존한다.
- 합성 현재 동의와 분류 근거를 각각 원 정책 및 검사한 문서 전체 digest에 결합했다. 근거가 없는 자유 서술·참조를 분석 경로에서 허용하지 않는다. C06 구조와 정확한 대상이 맞을 때도 승인 자격은 `APPROVAL_PROFILE_UNQUALIFIED`다.

## Test coverage summary

테스트 순서는 각 구성요소 구현 → 해당 단위 테스트 작성 → 해당 단위 테스트 실행이었다. 전체 집합은 승인 계획의 탐색 경로와 옵션으로 실행했다.

```bash
aidlc/spaces/default/intents/261202-issue-9/.aidlc-test-venv/bin/python3 -B -m unittest discover -s tests/u1_exchange -p 'test_*.py' -v
aidlc/spaces/default/intents/261202-issue-9/.aidlc-test-venv/bin/python3 -B -m unittest discover -s tests/u1 -p 'test_*.py' -v
aidlc/spaces/default/intents/261202-issue-9/.aidlc-test-venv/bin/python3 -B -m unittest discover -s tests/u1 -p check_preserved_contracts.py -v
git diff --exit-code 1d0205c8 -- spec/u1 tests/u1
```

신규 43개(구성요소별 7–8개 및 통합 4개), 기존 18개, 계약 보존 5개가 통과했다. NUM-01~16의 고정 기대값, 정상/변조 문서, 반복 및 16건 동시 검증을 실행했다. 기준 커밋과 #8의 추적 경로 비교에서 차이가 없었다.

독립 검토에서 재현된 사례를 회귀 검사에 추가했다.

- R-01. 교체 요청은 새 C05에 동일한 완전본 검증과 별도 C06 결합 검사를 적용한다. 0초 세션이 있으면 전체를 보류한다.
- R-02. 현재 동의와 내용 분류 근거가 있어도 C03의 자유 확장은 투영 단계에서 거절한다. Detail의 자유 확장은 등록 구조 검사에서 거절한다.
- R-03. 속도·페이스는 승인된 식으로 재계산하고, 승인된 재계산식이 없는 활동 거리·시간·심박의 `computed`는 `DEPENDENCY_UNQUALIFIED`로 보류한다.
- R-04. 한 종목에서 해당 지표의 입력 중 하나라도 `withheld`이면 그 합계도 `withheld`여야 한다.
- R-05. Calendar의 `PARTIAL`은 확인된 성공 세션과 성공 이외 상태가 함께 있을 때만 허용한다.
- R-06. 교체와 일반 개정은 같은 세션 버전 검사를 사용한다. 상속 기본 시각이 달라진 세션은 기존·신규 정책의 실제 UTC 시작 시각을 비교한다. 시작 시각이 달라진 세션은 새 세션 버전과 미래 처분 범위를 모두 요구한다. 기존 세션 삭제는 C07 처분 범위와 대조하고, 추가 세션은 별도 C06의 새 C05 전체 digest와 신뢰된 추가 게시 범위에 결합한다.
- R-07. STORE의 확인 근거와 현재 논리 버전은 C05 `versionId`와 일치해야 한다. 둘이 같은 다른 버전을 제공한 결과를 `REMOTE_CONFLICT`로 보류했다.
- R-08. RFC 3339의 `z`와 `Z`는 동일한 UTC로 판정하며 입력 문자열은 보존한다. 해석 불가 시각과 배타적 기간 끝은 `DATA_INVALID`로 판정했다.
- R-09. C08의 세션 결과와 확인 근거를 대상 C05의 실제 세션 및 C07의 확인된 전체 처분 범위에 대조한다. C07의 독립적으로 검증한 전체 영향 집합을 요청 digest에 결합한다. SELECTED_FUTURE와 ALL_FUTURE 모두에서 누락·무관 세션을 거절하고 전체 대상을 확인한 결과는 통과했다.
- R-10. C05 현지 시각의 UTC 환산 또는 현지 왕복 변환이 표현 가능한 범위를 벗어나면 `DATA_INVALID`와 `sessions.localTime`을 반환한다. 구조 검사를 통과하는 0001-01-01 서울 합성 계획으로 확인했다.
- R-11. Calendar의 일부 성공에 `lastSuccessfulAt`를 요구한다. 확인된 성공과 대기가 섞인 경우 시각이 있는 결과는 통과하고 누락된 결과는 `DATA_INVALID`로 판정했다.
- R-12. C07 결과의 근거에 있는 논리 버전과 호출자가 제시한 대상 버전을 원 요청의 `expectedVersionId`에 대조한다. 같은 잘못된 버전을 제시해도 `REMOTE_CONFLICT`로 보류한다.
- R-13. 확인된 성공 세션을 포함하는 Calendar `PARTIAL`은 C08 자체에서도 동일한 전체 대상 digest를 명시해야 한다. digest가 없으면 `OUTCOME_UNKNOWN`으로 보류한다.
- R-14. C05 Calendar 결과와 확인 근거의 세션은 계획 전체 digest·원 게시 workId에 결합한 게시 범위와 일치해야 한다. 두 대상 중 하나를 빠뜨린 결과를 보류하고, 원 작업의 대상이 하나뿐인 경우와 두 대상 모두 보고한 경우는 통과했다.
- R-15. 확인된 성공에 대해 세션별 원격 참조를 검증 근거와 대조한다. 두 세션의 참조를 맞바꾼 결과를 `REMOTE_CONFLICT`로 보류했다.
- R-16. 게시와 처분의 Calendar 결과 모두 같은 세션별 원격 참조 검사를 사용한다. SELECTED_FUTURE와 ALL_FUTURE 취소에서 참조 맞바꿈은 `REMOTE_CONFLICT`, 확인 근거 누락은 `OUTCOME_UNKNOWN`이며 원 참조가 일치한 결과는 통과했다.
- R-17. Calendar 결과는 C05 게시 또는 C07 처분에 결합한다. 같은 사용자이고 C08과 확인 근거의 digest가 모두 일치하더라도 C04 정책을 대상으로 한 결과는 `DATA_INVALID`다.

재검토용 추적성 검사에서 누락·고아 ID·잘못된 대상 경로는 0건이었다.

## Tests written but not executed

작성한 테스트는 모두 로컬에서 실행했다. 실제 Garmin·Drive·ChatGPT·Calendar 연결, 실제 승인 프로필과 정책 최신성·철회 증명, 실제 배포 환경의 tzdb·실행 한도·자유 서술 분류 근거는 후속 소비자의 적격성 검증 사항이다.

## Deviations from the plan

승인된 테스트 지침과 동일한 unittest 탐색을 가상환경의 Python으로 실행했다. 시스템 Python에는 `jsonschema[format]`의 선택 의존성이 빠져 있고 고정 버전 환경에서 #8 포맷 검사가 통과했다. 소스·스키마 대상은 승인 계획 범위 안이다.
