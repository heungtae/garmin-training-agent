# Garmin Personal API 구현 계획

## 범위와 영향

인증과 운동 목록·상세의 유한한 조회 경계를 구현한다. 영속 저장·예약과 전체 수집 파이프라인은 #12·#15·#16의 범위로 남긴다. [요구사항](../../inception/requirements-analysis/requirements.md) FR1~FR5, NFR1~NFR3에 연결한다. 수집 모듈과 그 소비자, 의존성 및 합성 테스트에 영향을 준다. `Cargo.toml`과 `Cargo.lock`은 TLS HTTP 클라이언트가 필요한 경우에만 변경한다. 기존 #11의 실행 제어 코드는 보존한다.

## 기준선

변경 전 `cargo test --locked --offline -p garmin-training-agent`는 library 44개 통과 후 CLI 16개 중 11개가 실패하여 종료 코드 101을 반환했다. `Unknown`, readiness 및 프로세스 경합 실패가 관측됐으며 원인은 아직 확인되지 않았다. 기존 실패를 이번 변경으로 인한 회귀나 해결된 문제로 취급하지 않는다.

## 구현 단계

- [x] Step 1: Garmin 공식 명세와 현재 지원 엔드포인트·페이지 매개변수, 오류 및 한계 근거를 확인해 계약·실조회 근거를 작성한다. 수정·삭제와 종료 보장이 불명확하면 미확인으로 표시한다. (FR4, FR5)
- [x] Step 2: 기존 Rust 테스트 실행기와 단위별 명령을 확인한다. 필요하면 검증된 TLS HTTP 의존성과 lockfile을 추가하고 민감정보가 명령 인자나 로그로 노출되지 않는 전송 경계를 마련한다. (FR1, NFR1, NFR2)
- [x] Step 3: 제품 수집 경계에서 비밀 키를 안전하게 전달하고 토큰 발급·목록·상세 조회를 구현한다. 오류를 인증·제한·네트워크·서버·형식 오류로 구분하고 민감한 응답을 오류에 싣지 않는다. (FR1, FR2, NFR1, NFR2)
- [x] Step 4: 수집 요청과 결과의 타입, 페이지 순회, 중복 방지와 유한 시간·응답·페이지 한도 및 불완전 상태를 구현한다. 종료 조건이나 원천 삭제·수정이 미확인이면 완전성을 주장하지 않는다. (FR2, FR3, FR5, NFR2)
- [x] Step 5: 테스트 설정과 합성 전송 대역을 사용해 인증, 목록·상세, 부분 실패, 경계·반복·시간·크기 제한 및 민감정보 비노출을 검증하고 단위별 테스트를 실행한다. (FR1~FR5, NFR1~NFR3)
- [x] Step 6: 허용된 Garmin 계정의 최소 조회 증거와 미검증 항목을 구분해 문서화한다. 테스트·실조회·기존 기준선 및 미해결 근거를 기록한다. (FR4, NFR3)
- [x] Step 7: 구현·검증 요약과 요구사항 추적을 작성하고 기존 테스트 기준선과 비교한다. (FR1~FR5, NFR1~NFR3)
- [x] Step 8: 종료 보장이 없는 빈 페이지는 명시적 미확인·불완전으로 반환한다. 외부 ID는 공식 계약에 따른 유효 형식을 확인하거나 원문을 안전하게 경로 인코딩해 보존하고 문자·선행 0·경계·경로 탈출 사례를 시험한다. (FR2, FR3, FR5, 리뷰 R-01·R-02)
- [x] Step 9: 공식 근거와 안전한 실증으로 미확인 계약·오류를 조사하고, 확인할 수 없는 사항은 차단 상태를 유지한 채 구현·검증 기록을 갱신한다. (FR4, NFR3, 리뷰 R-03)

## Assumptions

- Step 4: 호출 경계에는 요청 범위·유한 한도, 활동 결과·개별 오류·완전성 상태가 필요하다. 영속 저장 모델은 추가하지 않는다. (FR2, FR3)

## Testing Contract

```json
{
  "version": 1,
  "methodology": "test-after",
  "source": "org",
  "ordering": "implement each applicable testable layer, then write and run that layer's tests.",
  "scope": "poc",
  "test_strategy": "minimal",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    }
  ],
  "obligations": {
    "strategy": "minimal",
    "strategy_volume": [
      "One verifiable test per requirement at the narrowest effective level.",
      "At least one happy-path unit test per component.",
      "Unit tests are the default; a bugfix/security scope floor may require an integration or E2E regression when that is the narrowest level that reproduces the defect."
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
  "input_sha256": "sha256:b5e4d65f5800aa1399d2f9bd6bc2f805885840bf8f9faf9397d3fe5807088af1",
  "contract_sha256": "sha256:db464c3ba9d9d91b12bad902bab117a688bd6f9f9ca4d69ca7e8e7dba450b71d"
}
```
