# Build and Test 실행 결과

워크트리 내부 `.aidlc-test-venv/bin/python3`로 실행했다. 의존성 확인은 `No broken requirements found.`, 구문 검증은 `Parsed 5 modules`를 출력했다.

| 실행 | 종료 | 실행 수 | 성공 | 실패 | 건너뜀 |
|---|---:|---:|---:|---:|---:|
| `-B -m unittest discover -s tests/u1_exchange -p 'test_*.py' -v` | 0 | 43 | 43 | 0 | 0 |
| `-B -m unittest discover -s tests/u1 -p 'test_*.py' -q` | 0 | 18 | 18 | 0 | 0 |
| `-B -m unittest discover -s tests/u1 -p check_preserved_contracts.py -q` | 0 | 5 | 5 | 0 | 0 |
| `git diff --exit-code 1d0205c8 -- spec/u1 tests/u1` | 0 | — | — | — | — |

단위 테스트와 통합 테스트 총 66개가 통과했다. 별도로 실행한 통합 필터의 네 테스트는 S02 43개에 포함된다. Calendar 대상 유형·범위·세션 식별·버전·digest·원격 참조 확인을 함께 회귀 검증했다. unittest 실행에서 라인 커버리지 수치는 수집하지 않았다.

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| S02-PARSE | 승인 요구사항 FD03·FD05 | 등록 구조, 한도, Unicode 및 전체 JCS 대조 | 합성 검사 통과 | test_documents.py | build-and-test | Met |
| S02-NUM | FD08·NFR6 | NUM-01~16 정확 대조, 기간·오프셋·DST | 합성 검사 통과 | test_numeric_period.py, test_analysis.py | build-and-test | Met |
| S02-SHARE | WF3–4·NFR1·3 | 누락 판정, 전체 경로·동의·withheld, 진단에 금지 값 0건 | 합성 검사 통과 | test_analysis.py, test_projection.py | build-and-test | Met |
| S02-IDENTITY | WF5–7·NFR5 | 전체 digest·버전·세션 범위·증거 대조 | 합성 검사 통과 | test_plans.py | build-and-test | Met |
| S02-REPLAY | FR3.6·FR3.9 | 반복·동시 판정 일관성, 입력 불변 | 16건 동시 처리 검사 통과 | test_exchange_integration.py | build-and-test | Met |
| S02-REGRESSION | #8 기준 및 Testing Contract | 기존 테스트 통과 및 기준 경로 무변경 | 18+5 통과, diff 종료 0 | test-results.md | build-and-test | Met |
