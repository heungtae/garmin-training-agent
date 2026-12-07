# #9 S02 코드 생성 계획

## Summary

- Builds: U1 교환 문서의 로컬 구조·의미 검증과 합성 적합성 판정.
- Touches: `src/u1_exchange/`, `tests/u1_exchange/`, 코드 생성 기록. #8의 고정 스키마·레지스트리·fixture는 그대로 사용한다.
- Tests: 검증 구성요소별 5~8개 단위 테스트, 핵심 경로 통합 테스트, NUM-01~16 표 기반 사례 및 #8 회귀.

## 구현 순서와 추적

User Stories 단계가 생략되어 승인된 FR·NFR·WF·FD로 각 단계를 추적한다. 각 구현 단계 바로 다음에 해당 테스트를 작성하고 실행한다.

- [ ] Step 1. 기존 Python 실행기와 고정 레지스트리, Draft 2020-12 의존성 및 #8 회귀를 확인한다. `tests/u1_exchange/`에 별도 unittest 탐색 범위와 필요한 의존성 버전 제약을 둔다. 실제 원격 접근 없이 고정 리소스만 해석한다. WF1, FR4.3.
- [ ] Step 2. `src/u1_exchange/documents.py`에서 신뢰된 입력 한도에 따른 바이트·깊이 검사, 엄격한 UTF-8/JSON, 등록 스키마 선택과 구조 판정, RFC 8785 문서 전체 SHA-256을 구현한다. JCS 구현은 UTF-16 키 순서와 ECMAScript 숫자 직렬화의 적합성 벡터로 검증한다. 전체 내용 digest와 실제 승인 자격은 별도 판정이다. WF1–2, FD01–05, FR4.3–FR4.6, FR5.8, FR6.10, FR7.3, NFR1·5.
- [ ] Step 3. `test_documents.py`에서 단일 BOM, 중복 키·후행 데이터·비객체·Unicode·비유한 숫자 거절, 누락/초과 한도, 미등록 정의, JCS 숫자·키 경계 및 digest 재현성을 검사한다.
- [ ] Step 4. `src/u1_exchange/numeric_period.py`에 GTA-NUMERIC-1의 30+18자리 정확 합계, 256자리 유리수 중간값, 소수 6자리 HALF_EVEN, 정규형 오차 0 대조, 상태·단위·계산 근거 검사를 구현한다. 신뢰된 적격 tzdb 입력으로 기간 시작 포함·끝 제외, DST 및 원 오프셋 일관성을 확인한다. WF2–3·5, FD06–10·16·22, FR2.7·FR2.9·FR4.6·FR4.7·FR6.2, NFR6.
- [ ] Step 5. `test_numeric_period.py`에서 NUM-01~16, 30/31·18/19·256/257자리, 근거 누락, 단위 혼재, 양수 소실, 분모 0, 기간 및 DST 경계를 검증한다.
- [ ] Step 6. `src/u1_exchange/analysis.py`에서 C03 root 및 Detail의 `snapshotId`, `sourceSnapshotRef`, `subjectRef`, `projection`, 기간, descriptor/운동 순서·유일성·개수·집계를 대조한다. 로컬 합성 읽기 결과를 입력받아 잘못된 계보/구조를 DATA_INVALID로, 미도착/미확인 버전/다른 digest를 SOURCE_INCOMPLETE와 PARTIAL로 처리한다. 원천 선언과 실패 조각을 보존하며 EMPTY와 NEVER_COLLECTED를 구분한다. WF3, FD11–16, FR3.6·FR3.9·FR4.1·FR4.4·FR4.7·FR4.9.
- [ ] Step 7. `test_analysis.py`에서 정상 분할·겹치는 조각 기간, 동일 ID·순서·개수·계보 위반, 조각 누락·읽기 실패·버전/digest 불일치, PARTIAL 유지, 0건 상태를 검증한다.
- [ ] Step 8. `src/u1_exchange/projection.py`에서 신뢰된 설정과 소비 연결이 제공한 전 경로의 C04 `service`, `purpose`, `targetAlias`별 유일한 grant를 검사한다. 승인된 분석용 9개 필드의 ASCII 정렬 집합을 C03 `projection.allowedFieldPaths`와 정확히 대조한다. 현재 동의의 확인 상태, 최소 메타데이터, 미승인 필드와 역산 가능한 파생 지표의 withheld를 검사한다. WF4, FD17–20, FR4.10·FR8.7, NFR1·3.
- [ ] Step 9. `test_projection.py`에서 C03 독자 경로 생략과 grant 누락/과다/부족, 중복·다른 목적·철회, 양쪽 일치와 추가 `plan.sessions`, withheld 및 진단 정보 비노출을 검사한다.
- [ ] Step 10. `src/u1_exchange/plans.py`에서 C05 전체 계획·세션·기간·주차·개정 의미를 검사하고 C06의 대상·전체 digest·정책 digest·사용자·행위를 대조한다. 합성 FD23 입력으로 같은 버전 내용 변경, 동시 형제, 과거 버전, 읽기 전후 메타데이터 변화를 판정하며 확정 계보·이전 유효본은 보존한다. C07의 정확한 미래 관리 대상, 승인된 변경과 영향 범위, C08 결과의 대상·버전·증거 표현도 승인 계약과 대조한다. WF2·5–7, FD02·21–26, FR5.4·FR5.8–FR5.11·FR6.2·FR6.6·FR6.8·FR6.10·FR6.12·FR7.1·FR7.3·FR7.4·FR7.7–FR7.9·FR9.5, NFR5.
- [ ] Step 11. `test_plans.py`에서 설명·가정·x_note 변경, 잘못된 행위·정책·대상, 세션/기간 위반, 합성 충돌과 이전 유효본 보존, 완료 세션 제외, 부적격 승인 및 독립 결과 상태를 검사한다.
- [ ] Step 12. `test_exchange_integration.py`에서 등록 구조 검사와 의미 판정의 연결, 구조를 통과한 의미 변조, 동일 입력 반복·동시 판정과 입력 불변을 확인한다. #8 기준 파일 보존과 기존 테스트를 재실행한다. 코드 요약과 추적 파일에 실제 명령·판정·제한 및 미해소 적격성을 기록한다.

기존 wire 엔티티와 등록 ID를 사용하며 새 wire 모델이나 영속 저장소가 필요하지 않다. 트랜잭션, UI, 엔드포인트, 인프라 및 실제 외부 자격 검증은 후속 소비자와 실행 환경의 책임이다. C01~C08 또는 레지스트리의 변경 필요성이 드러나면 감독자에게 계약 결정을 요청한다.

## 재검토 후 수정 계획

- [ ] Step 13. R-06의 C07 교체 검사에 기존 세션 개정 규칙을 적용한다. 추가·수정·삭제 세션을 모두 비교하고 신규 게시 범위와 기존 미래 관리 세션 처분 범위를 구분해 대조한다. R-07의 C08 STORE 검사는 대상 C05의 논리 버전, 확인 근거와 현재 버전을 함께 대조한다. BR5.4·BR6.3·CR12, FR9.5, WF6–7.
- [ ] Step 14. `test_plans.py`에서 동일 세션 버전의 내용 변경, 요청 범위 밖 변경, 신규 세션 누락 및 확인 근거와 현재 버전만 일치하는 STORE 판정을 회귀 검증한다. 정상 교체와 일치하는 저장 결과를 함께 비교한다.
- [ ] Step 15. R-08의 활동 시간 파싱과 정렬에서 등록 형식의 소문자 `z`를 대문자 `Z`와 같은 UTC로 해석한다. 원문은 보존하고 해석 오류는 계약의 오류로 반환한다. WF3, NFR6.
- [ ] Step 16. `test_numeric_period.py`와 `test_analysis.py`에서 두 UTC 표기의 기간·정렬 판정과 원문 보존, 잘못된 시각의 오류 경계를 검증한다. 신규 검사, R-01~R-05 회귀 및 #8 보존을 재실행하고 독립 재검토에 인계한다.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "test-after",
  "source": "org",
  "ordering": "implement each applicable testable layer, then write and run that layer's tests.",
  "scope": "refactor",
  "test_strategy": "standard",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    }
  ],
  "obligations": {
    "strategy": "standard",
    "strategy_volume": [
      "Five to eight tests per component.",
      "Unit tests plus integration tests for key boundaries.",
      "Add E2E, performance, or security tests when requirements demand them."
    ],
    "scope_floor": [
      "Keep the existing test suite green.",
      "This scope adds no extra new-test floor beyond the selected test strategy."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "test-after",
    "runner_step": "Verify the existing test runner/configuration and record the exact unit-scoped command.",
    "runner_ready_before_first_test": true,
    "testable_layers": [
      "Data model / database behavior",
      "Repository / data access",
      "Business logic",
      "API / endpoint",
      "Frontend behavior"
    ],
    "steps": [
      "Project structure and production configuration skeleton.",
      "Verify the existing test runner/configuration and record the exact unit-scoped command.",
      "Data model / database behavior - implement.",
      "Data model / database behavior - write and run its tests after implementation.",
      "Repository / data access - implement.",
      "Repository / data access - write and run its tests after implementation.",
      "Business logic - implement.",
      "Business logic - write and run its tests after implementation.",
      "API / endpoint - implement.",
      "API / endpoint - write and run its tests after implementation.",
      "Frontend behavior - implement.",
      "Frontend behavior - write and run its tests after implementation.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:799a1d3e8f34720d44c2d7f1589b5848405601e14b2630153213479369ec83bf",
  "contract_sha256": "sha256:945dec14e60e19b8af96bbd38795899fbfa2e69bf2bd718025ac3140c05f733d"
}
```
## 두 번째 재검토 후 수정 계획

- [ ] Step 17. C08 검증에서 C07의 확인된 전체 처분 세션과 결과를 대조하고, 원 대상 논리 버전 및 확인된 성공의 전체 대상 digest를 결합한다. R-09·R-12·R-13, WF7·CR12·FR9.5.
- [ ] Step 18. 일부·무관 세션, 잘못된 논리 버전, digest 없는 부분 성공의 거절과 정상 결과를 회귀 검증한다. 기존 검사와 #8 파일 보존을 확인한다.

## 세 번째 재검토 후 수정 계획

- [ ] Step 19. C05 Calendar 결과가 원 게시 작업의 신뢰된 전체 세션 범위와 세션별 원격 참조에 일치하는지 검증한다. 대상 계획 digest·버전과 기존 C07 판정을 보존한다. R-14·R-15, WF7·CR12·BR7.3.
- [ ] Step 20. 게시 범위 일부 누락과 원격 참조 맞바꿈을 거절하고 정상 전체 결과를 수락하는 회귀를 실행한다. 기존 회귀 및 #8 계약 보존을 확인한다.

## 네 번째 재검토 후 수정 계획

- [x] Step 21. Calendar 결과의 대상 종류를 C05 게시 또는 C07 처분으로 제한하고 C07의 성공 세션 원격 참조도 독립 확인 근거와 대조한다. R-16·R-17, BR7.3·CR12.
- [x] Step 22. 정상 게시·취소, 취소의 원격 참조 맞바꿈, C04 대상 거절을 확인한다. 이전 Calendar 범위·대상·버전·원격 참조 회귀와 #8 보존 검사를 함께 실행한다.

