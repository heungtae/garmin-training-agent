# R-05 입력 명세 및 합성 검증 계획

## Summary

두 번째 수정에서는 R-02의 NFR2 추적 대상을 실제 공유 경로 대조 기록으로 연결한다.

수정 범위는 R-01과 R-02다. 기존 산출물을 유지하고 아래 두 단계로 합성 판정과 보존 증거를 보완한다.

#12와 #14의 논리 입력, #15의 발행 보류 조건, 후속 통합에서 검증할 의존성을 문서로 정리한다. 합성 사례와 독립적인 예상 결과를 비교하는 검증을 추가한다. 실제 제품 로직, 공유 계약, 호스트와 배포 설정은 이번 작업 범위 밖이다.

- [ ] Step 1. FR1–FR4와 NFR1–NFR2에 따라 이 단계의 `registration-inputs.md`에 #12·#14 논리 입력, 유효성 판정, #11 기반 및 #15 연동 인수 조건을 작성한다. 기존 공유 형식이나 필드를 추가하지 않는다.
- [ ] Step 2. `python3 -m unittest`의 기존 표준 라이브러리 실행 환경을 확인한다. 시나리오 파일과 검증 파일을 `tests/r05/`에 두고 별도 의존성 설치나 공용 테스트 설정 변경 없이 정확한 실행 명령을 사용한다.
- [ ] Step 3. FR1–FR4와 기능 설계 V01–V09를 `tests/r05/registration-input-cases.json` 및 `tests/r05/test_registration_inputs.py`로 검증한다. 두 성공 목적, 의도와 개정의 정상 및 개별 실패, 최초 설치 관측 실패, 실제 단위 쌍과 개별 속성, 발행 경계 변경·미입증, 중단·재시도에 대해 합성 입력과 저장된 예상 결과를 대조한다. 합성 판정은 제품 증거에서 제외한다.
- [ ] Step 4. `code-summary.md`와 `traceability.json`에 실행 결과와 범위를 기록한다. 실제 보호 저장, 확정 개정 연결, #15 실제 발행 및 #11 제거/Ubuntu 검증은 통합에 필요한 미검증 조건으로 남긴다.
- [x] Step 5. R-01에 따라 `tests/r05/test_registration_inputs.py`의 합성 판정에서 필수 단위 기대값 집합을 확인한다. 기대값을 각각 누락하고 초기·최종 관측값만 동일하게 변경해도 보류되는 회귀 사례를 실행한다.
- [x] Step 6. R-02에 따라 기준 입력과 개별 변경으로 만들어지는 모든 합성 사례의 데이터 값을 검증한다. 기준 커밋과 작업 트리의 `spec/`, `src/` 및 기존 U1 계약 테스트 경로의 변경 및 새 파일을 확인하고 결과를 `code-summary.md`에 기록한다.
- [x] Step 7. NFR2의 추적 대상을 `code-summary.md`에 연결하고 공식 추적성 검사로 확인한다.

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
