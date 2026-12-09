# U2 기반 코드 생성 계획

검증 순서는 Testing Contract의 `test-after`와 Minimal 전략을 따릅니다. 승인 설계는 [기능 명세](../functional-design/functional-spec.md)와 [규칙](../functional-design/rules.md)에 있습니다.

- [ ] Step 1 — FR1 / BR1.1. 보존된 #11에서 루트 `Cargo.toml`, `rust-toolchain.toml`, `crates/u2-linux-agent/Cargo.toml`의 단일 멤버·패키지·툴체인 설정을 추출합니다. `Cargo.lock`을 새 멤버 구성에 맞춰 생성하고 `src/lib.rs`에는 두 기반 모듈만 연결합니다.
- [ ] Step 2 — FR1 / BR1.1. Cargo 내장 테스트 하네스와 고정 툴체인에서 U2 라이브러리 하네스가 구성되는지 확인합니다. `cargo metadata --locked --offline --no-deps --format-version 1`로 단일 멤버, 라이브러리 대상 및 의존성 구성을 확인합니다.
- [ ] Step 3 — FR2 / BR2.1 / ENT-001. `src/installation_identity.rs`에 설치 파일 관측(장치, inode, 변경 시각 초·나노초)의 기존 식별 표현과 동일성 대조를 추출합니다. 누락을 독립 판정하며 호스트 파일 접근과 지속적인 설치 소유 판단은 제외합니다.
- [ ] Step 4 — FR3 / BR3.1–BR3.2 / ENT-002–ENT-003. `src/confirmed_removal_request.rs`에 요청 ID, 목적, 원본 대상 참조 집합과 확인의 요청 ID 및 원본 참조 집합을 받는 내부 검증을 구현합니다. 원본 집합의 정확한 비교와 호출자가 제공하는 해석 성공 검사를 분리합니다. 빈 범위와 불일치를 미확인으로 반환합니다. #11 토큰과 상태 배열의 동등성은 미확인으로 기록합니다.
- [ ] Step 5 — FR2–FR3. 두 기반 모듈 파일에 `#[cfg(test)]` 합성 단위 테스트를 추가하고 [단위 테스트 지침](unit-test-instructions.md)의 명령을 실행합니다.
- [ ] Step 6 — FR1 / NFR1. 포맷, Clippy, 잠금 워크스페이스 테스트와 기존 U1 검증을 실행합니다. 코드 요약과 추적성에 파일 소유권, #11 대응 근거, 확인되지 않은 계약 호환성, #12·#14·#15 의존성, 실행 결과를 기록합니다.

- [x] Step 7 — FR3 / BR3.1 / R-01. `validate_confirmed_removal_request` API 문서에 호출자가 원본 `WorkRef` 식별을 보존해야 한다는 전제를 명시합니다. 정렬과 동등성은 원본 참조의 식별 기준을 따르며, 해석된 대상이나 정규화된 값으로 원본 참조를 대체하면 안 됩니다. 기존 검증 로직을 유지하고 잠금 오프라인 단위 테스트, 포맷, Clippy를 다시 실행한 뒤 독립 재검토를 받습니다.

제거 CLI, 호스트 및 systemd 변경, 공유 스키마 변경, Ubuntu 관리자 검증은 이번 구현 범위에서 제외합니다.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "test-after",
  "source": "org",
  "ordering": "implement each applicable testable layer, then write and run that layer's tests.",
  "scope": "refactor",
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
  "input_sha256": "sha256:4e7a334edd2fd4dc1b8ba21e6af1bc9f8f523b8a9b8d5b2f60b2d60f692c508c",
  "contract_sha256": "sha256:d60665a05f33f2164de76aaf0a547100d4ab171e0a9d6e055ee2a17a95ac8883"
}
```
