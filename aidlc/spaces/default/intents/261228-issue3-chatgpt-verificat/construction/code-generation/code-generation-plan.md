# 이슈 #3 코드 및 검증 계획

## Summary

- Builds: 직접 관측 결과를 구분하는 합성 검증 도구와 이슈 #3 근거 기록
- Touches: `scripts/issue3_probe.py`, `tests/issue3/test_probe.py`, 이 작업의 코드·검증 기록
- Tests: 핵심 단위 테스트 5~8개와 합성 경계 통합·보안 회귀 테스트

## 범위와 순서

사용자 스토리 산출물은 없으므로 승인된 [요구사항](../../inception/requirements-analysis/requirements.md), [성능 설계](../nfr-design/performance-design.md), [보안 설계](../nfr-design/security-design.md), [신뢰성 설계](../nfr-design/reliability-design.md)를 기준으로 추적한다. 이 작업의 도구는 제품 배포 경로가 아니라 합성 검증을 위한 것이다. 기존 파일과 다른 이슈 소유 소스는 변경하지 않는다.

- [ ] Step 1: 기존 Python `unittest` 실행 환경과 기존 테스트 명령의 실행 가능성을 확인하고 변경 전 관련 테스트 기준을 기록한다. 추가 테스트 설정 파일이 필요 없으면 표준 실행기를 그대로 쓴다. [NFR5]
- [ ] Step 2: `scripts/issue3_probe.py`에 합성 입력의 크기·깊이·호출 수 제한, 불완전 응답 판정, 원본과 반환 바이트의 길이·내용 비교, 명시적인 상태·안전한 재개 판단을 구현한다. 실제 토큰·파일 ID·활동 데이터와 네트워크 호출은 포함하지 않는다. 제한은 이 로컬 도구에서만 강제하며 외부 연결 도구의 강제 기능을 주장하지 않는다. [FR1.3, FR3.1–FR3.3, NFR1–NFR5]
- [ ] Step 3: `tests/issue3/test_probe.py`에 표준 `unittest`로 핵심 5~8개 테스트 및 연결 경계의 합성 통합 사례를 작성하고 실행한다. 크기·깊이·호출 수의 정상/동일/초과, 완전·부분 바이트 비교, 응답 유실 후 중복 쓰기 차단 및 시간 제어 불가를 포함한다. 외부 네트워크는 모의하며 실연동으로 주장하지 않는다. [FR1.3, FR3.1–FR3.3, NFR4–NFR5]
- [ ] Step 4: 연결된 Drive 도구의 사용 가능한 기능을 직접 확인한다. 합성 파일의 생성·관측·정리 경로를 사전에 확인하고 정리 가능성과 대상 신원을 확인할 수 있는 경우에만 최소 합성 파일을 시험한다. 불가능하면 쓰기를 건너뛰고 이유와 잔여 위험을 남긴다. 식별자·실제 파일·개인정보는 기록하지 않는다. 호출 불가·거부·미지원과 미시험을 구분하고 웹·모바일은 미검증으로 남긴다. [FR1.1–FR1.3, FR2.1–FR2.2, FR3.2, NFR1–NFR3]
- [ ] Step 5: 정책·철회·승인 및 원격 버전의 실제 검증 가능성을 도구와 기존 설계에서 판단하고 직접 관측·공식 문서·합성 검증을 구별한 근거 및 지원 행렬을 이 작업 기록에 작성한다. 확인 불가한 실제 전송·게시를 보류하고 합성 파일 정리 결과를 기록한다. [FR2.1–FR2.2, FR4.1, NFR3–NFR5]
- [ ] Step 6: 새 테스트와 기존 관련 제품 테스트의 결과, 미실행 항목, 요구사항 추적 및 후속 작업을 코드 요약에 기록한다. 이슈 링크 및 PR·머지 상태는 실제 이행된 사실만 기록한다. [FR4.1–FR4.2, NFR5]

데이터베이스·API 서버·UI·배포 구성 변경은 적용 대상이 아니다. 연결 도구 제어 밖의 응답 크기 또는 실행 시간은 보장하지 않으며, 중단 후 파일이 남을 수 있는 경우 정리 미확인 상태를 표시한다. 사용자가 직접 웹·모바일에서 확인하는 일은 #3 완료 조건에 포함하지 않는다.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "test-after",
  "source": "org",
  "ordering": "implement each applicable testable layer, then write and run that layer's tests.",
  "scope": "security-patch",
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
      "Include a targeted regression for the bug or vulnerability.",
      "Keep the existing test suite green."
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
  "input_sha256": "sha256:bffe95a2ca1ea58dfd518cfb21452c126c4b3f25949cb73dd0c2d2cdc20cf819",
  "contract_sha256": "sha256:a439f18a7dfb866ae5846a25823fb41ba7cb5e6076098d6c3c369d3a57ed8dd7"
}
```
