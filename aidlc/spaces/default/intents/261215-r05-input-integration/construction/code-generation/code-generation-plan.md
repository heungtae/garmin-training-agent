# R-05 최소 입력 통합 코드 생성 계획

## Summary

- Builds: 설치 인스턴스와 #12 보호된 등록 의도, #14 현재 유효 확정 개정을 같은 시도에서 대조하는 U2 내부 입력 판정
- Touches: Cargo 작업 공간, `crates/u2-linux-agent`의 최소 기반·입력 판정·테스트, `tests/r05`의 원본 합성 검증
- Tests: 신규 Rust 합성 통합 테스트 약 12개 그룹, 기존 Rust 기반과 원본 Python R-05·U1 회귀

## Implementation Steps

- [x] **Step 1. 기준선과 실행 환경 확인 (FR1, NFR1).** 제품 변경 전에 `f1be543` 기준의 기존 U1 교환·구조·보존 회귀를 실행한다. Rust 1.93.1과 Cargo, rustfmt, Clippy의 설치 상태를 확인한다. 기준과 참조 사이의 파일 경로·소유권을 대조해 가져올 파일에 기존 사용자 변경이나 충돌이 없는지 확인한다.
- [x] **Step 2. 승인된 U2 최소 기반과 테스트 구성 반영 (FR1, NFR1).** `fe461ab`에서 `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/u2-linux-agent/Cargo.toml`, `crates/u2-linux-agent/src/lib.rs`, `installation_identity.rs`, `confirmed_removal_request.rs`만 취한다. 마지막 두 경로는 같은 `src/`에 있다. Cargo의 기본 Rust 테스트 구성과 잠금 파일을 사용하고 설치 식별·확인된 제거 요청 기반의 기존 라이브러리 테스트를 먼저 실행한다. 참조 브랜치 전체 병합은 범위 밖이다.
- [x] **Step 3. 입력 모델과 신뢰된 관측 경계 구현 (FR1~FR4, BR1.1~BR1.4).** `crates/u2-linux-agent/src/registration_inputs.rs`에 U2 내부 라이브러리 진입점을 만들고 `src/lib.rs`에 연결한다. `RegistrationTarget`의 설치 식별·구성 ID·확정 개정·예약 ID·작업 목적, `ObservedInstallation`, `ObservedRevision`, `ObservedIntent`, 범위와 판정을 가진 `InputAttempt`를 설계대로 표현한다. 설치 관측과 `ProtectedIntentEvidence`, `CommittedRevisionEvidence`는 각각 해당 내부 관측 출처와 발급 시 범위 및 대상에 결속한다. 발급 근거 생성은 지정된 신뢰 경계로 제한하고 호출자는 비교 대상만 제시한다. 범위를 확보한 뒤에만 시도를 생성하고 실패 시 입력 조회 전 보류한다. 확인은 현재 범위에서 읽은 세 입력과 관측 시작부터 판정까지 보호 상태·개정·설치를 포함한 관련 변경이 없다는 근거를 요구한다. 새 호출에서 이전 범위의 동일 값이 반환되거나, 근거가 없거나 유효하지 않으면 보류한다. 재시도는 새 범위를 열어 세 출처를 모두 다시 읽는다.
- [x] **Step 4. 합성 관측 테스트 작성 및 실행 (FR1~FR5, BR1.5, NFR2).** `crates/u2-linux-agent/tests/registration_inputs.rs`에서 같은 제품 판정 함수를 현재 범위·신뢰 근거·변경을 제어하는 합성 제공자로 호출한다. 두 목적의 정상 일치, 세 출처 실패와 결속 필드별 오류, 보호·확정 근거 부재 및 범위·대상·발급 주체 불일치, 관측 중 변경·원복과 일관성 미입증을 검증한다. 이전 범위의 설치·개정·의도 반환을 각각 보류하는 사례와 정상 재시도의 범위 및 세 출처 호출을 확인한다. 범위 확보 실패에 `Hold` 및 조회 0회를 확인한다.
- [x] **Step 5. 원본 사례 및 기존 공개 계약 회귀 검증 (FR5, NFR1~NFR2).** `21ef58b`에서 `tests/r05/registration-input-cases.json`과 `tests/r05/test_registration_inputs.py`를 선별해 원본 기대값을 보존하고 Python 합성 모델을 실행한다. 원본 V01~V09 그룹의 현재 구현 대응과 #15 보류 사례를 `code-summary.md`에 기록한다. U1 테스트·계약 경로를 기준선과 대조하고 같은 회귀 명령을 재실행한다.
- [x] **Step 6. 검증 증거와 추적성 정리 (FR1~FR5, NFR1~NFR2).** Cargo 포맷·Clippy, Rust 기반 및 입력 검증, Python 합성·기존 회귀의 실제 결과를 기록한다. 승인된 설계와의 연결을 `traceability.json`에 남기고 코드와 테스트의 독립 검토를 받는다.

## Product Boundary

## Review Revision

- [x] **Step 7. 독립 출처 및 재시도 검증 (FR2~FR4).** 합성 제공자의 개정과 의도 값을 독립적으로 제어해 각 출처의 구성 ID·개정 불일치를 개별 검증한다. 정상 일치 후 변경되거나 누락된 입력으로 재시도하는 경우 각각의 판정과 재관측을 확인한다.
- [x] **Step 8. 원본 입력 사례의 독립 재현 (FR1~FR4, FR5).** `registration-input-cases.json`의 입력 경계 범위 사례를 원본 변경 하나씩 독립 적용해 Rust 판정 경로에서 실행한다. 특히 의도 설치 불일치는 의도 출처만 변경하고 설치 출처는 일치시킨다. 누락, 읽기 불가, 결속 필드별 불일치, 미확정 개정, 설치 누락·불일치는 각각 분리된 케이스로 판정한다. 각 행에 원본 ID·사례명·기대·Rust 실제·테스트명·적용 범위를 대응시킨다. 실제 timer/oneshot 상태와 시도 중 실제 단위 변경만 요구하는 사례는 #15 후속으로 분리한다. Rust 라이브러리 22개 테스트 중 새 독립 사례 replay 포함 모두 통과했다.
- [x] **Step 9. 수정 후 검증과 추적성 정리 (FR1~FR5, NFR1~NFR2).** Rust 입력 판정과 U1 회귀, Python 원본 모델, 포맷·Clippy를 다시 실행한다. 독립 검토에 사례별 원본 조건과 실제 Rust 판정의 일대일 근거를 제출하고, 코드와 문서 간 차이를 `code-summary.md` 및 `traceability.json`에 반영한다. Rust 22+1, Python R-05 3, U1 교환 43, U1 18, 보존 계약 5, 포맷·Clippy·기존 U1 변경 없음 검사 및 READY 독립 검토가 확인되었다.

내부 관측 인터페이스와 입력 판정의 동작을 합성 제공자로 검증한다. 운영 저장소 및 확정 개정 제공자의 권한과 관측 범위가 확인돼야 실제 입력을 판정할 수 있다. 해당 근거를 제공하지 못하는 경로는 보류한다. 공유 계약이나 승인된 설계를 변경해야 하는 경우 적용 전에 포트폴리오 감독자에게 결정을 요청한다.

실제 timer/oneshot 대조·소유 근거 발행, Ubuntu 관리자 환경 및 호스트 변경, 배포, #11 재개와 실제 제거는 후속 범위다. Rust 통합 판정, 원본 합성 발행 모델, `c36ba56` 실환경 V-01~V-05의 결과는 각 실행 근거에 맞춰 기록한다. [승인된 기능 설계](../functional-design/functional-spec.md)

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
