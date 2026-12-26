# U2 L01 구현 계획

## Summary

- Builds: 기존 R-01~R-04 수정 보존, 확인된 신규 예약 중단 경로와 R-05·R-06 보완
- Touches: 루트 Cargo 메타데이터, crates/u2-linux-agent, L01 설치 및 검증 도구, 인텐트 증거
- Tests: 실제 CLI 호출 경계의 소유 확인·예약 중단·미확인 보류 회귀와 기존 Rust/U1 검증

[기능 명세](../functional-design/functional-spec.md), [비기능 설계](../nfr-design/logical-components.md), [호스트 구성](../infrastructure-design/infrastructure-specification.md), [인도 계획](../../../inception/delivery-planning/bolt-plan.md)을 적용한다. 호스트에서 Ubuntu 26.04, x86_64, systemd PID 1, Cargo 및 rustc 1.93.1을 관측했다. 깨끗한 대상·필요 관리 권한·실제 등록 범위는 실행 시 별도로 검증한다.

## Steps

- [ ] Step 1 · US1.1 · 루트 Cargo 워크스페이스 및 `garmin-training-agent` 실행 패키지의 최소 빌드·테스트 러너를 구성한다. 7개 소유 모듈 경계는 승인된 이름과 의존 방향을 사용한다. 최초 테스트 전에 패키지 명령이 실행되는지 확인한다.
- [ ] Step 2 · US1.2 · 제거 경계 Red. MaintenanceRequest의 확인된 영향 범위, 등록·진행 상태 보존, 취소·범위 불일치·부분 실패·재시도의 실패 테스트를 먼저 작성해 실패를 확인한다.
- [ ] Step 3 · US1.2 · 제거 경계 Green 및 Refactor. MaintenanceRequest, ScheduleRegistration, ExecutionRecord의 승인된 논리 경계를 사용한다. 확인된 범위의 새 실행 중단, 기존 자료 및 진행 중 효과 보존, 별도 데이터 삭제 확인과 안전한 오류를 구현한다. 후속 자료 소유자를 대리해 삭제하지 않는다.
- [ ] Step 4 · US1.1 · 초기화 및 설치 경계 Red. 지원 OS·권한·도구, 한국어 상태, 재실행·경로 이탈·쓰기 실패의 실패 테스트를 작성한다. RuntimeConfiguration과 ScheduleRegistration의 초기화·유효본·등록 관측 상태를 별도 시험한다.
- [ ] Step 5 · US1.1 · 설치 경계 Green 및 Refactor. 검증된 후보·등록 관측 조건을 구현하고 실행 진입과 예약 상태를 구별한다. 설치 구성은 승인된 OS 관리 범위 및 비-root 앱 실행을 유지한다. 승인된 U1 명세를 보존한다.
- [ ] Step 6 · US1.1 및 US1.2 · CLI·저장·시스템 관리자 경계의 통합 Red–Green–Refactor를 기록한다. 합성 환경에서 비밀 비노출, 장애·재시도·동시성, 다른 등록 보존을 확인한다. 6개 후속 소유 모듈에는 경계 검사를 적용하며 실제 호출이나 가짜 업무 성공은 추가하지 않는다.
- [ ] Step 7 · US1.1 및 US1.2 · 실제 사용하는 기술 후보의 버전·feature·호환 근거를 기록한다. 확인한 도구 체인과 그래프만 고정하고 Cargo.lock을 검증한다. 기존 U1 회귀, Rust 포매터·린트·빌드·테스트를 실행한다. 전체 구현 후 가능한 깨끗한 Ubuntu 설치·실행·제거를 실행하고 조건 미충족은 미검증으로 기록한다.
- [ ] Step 8 · US1.1 및 US1.2 · 승인 규칙과 추적표, 변경 파일, 실행 명령·증거·미검증 조건을 기록한다. 검증 속성은 합성, 통제 실행, 실제 환경으로 구별해 개별 PR 검토 자료에 연결한다.

자료의 원 소유 모듈·엔티티·공유 계약에 새 결정을 추가하지 않는다. 계획상 확인한 리뷰 위험은 구현·검증 시 상태 관측, 추적 및 보존 증거로 다룬다. 목적별 업무 실행 및 외부 서비스 연동은 후속 범위다.

## 검증 재진입 수정 범위

[실패 기록](../../build-and-test/test-results.md)의 첫 재진입과 기존 독립 리뷰 R-01~R-04를 근거로 한다. 아래 단계는 이전에 수행한 구현을 보존하면서 해당 경계를 수정한다.

- [ ] Step 9 · US1.2 · R-01/R-02 Red–Green–Refactor. 소유 또는 유효 구성을 입증하지 못하거나 다른 등록과 연계된 타이머는 변경하지 않는다. 확인 값을 실제 설치 인스턴스와 등록 구성에 결합하여 미리보기 후 교체 또는 구성이 달라진 경우 재확인한다. 관련 없는 단위·drop-in·연계 효과가 생기지 않는 회귀를 검증한다.
- [ ] Step 10 · US1.2 · R-03 Red–Green–Refactor. 승인 범위와 효과의 대조 근거를 기존 MaintenanceRequest·ScheduleRegistration 경계에서 OS 변경 전에 보호된 로컬 상태로 지속한다. 부분 적용과 프로세스 중단 후에는 원 의도와 실제 등록 관측을 대조하고 적용·미완료·미확인 범위를 구분한다. 승인 범위를 확대하지 않고 재시도한다.
- [ ] Step 11 · US1.1 및 US1.2 · R-04 Red–Green–Refactor. 관리 제거와 비관리 초기화가 중첩될 때 현재 설치 인스턴스에 대한 상태 확정을 보호한다. 별도 프로세스가 경합해도 제거된 설치의 초기화가 성공하지 않는 회귀를 검증한다.
- [ ] Step 12 · US1.1 및 US1.2 · 기존 승인 검증 명령과 회귀를 실행하고 새 독립 리뷰를 받는다. 기존 NOT-READY 근거와 원 항목을 보존한다. 검증은 합성과 실제 환경을 구분한다. 호스트 서비스 설정을 변경하지 않으며 관리자 Ubuntu 종단 조건은 격리 검증 근거를 확보할 때까지 미검증으로 기록한다.

## 두 번째 검증 재진입 수정 범위

이전 독립 재검토의 R-01~R-04 수정과 NOT-READY 이력을 보존한다. R-05의 FR1.1·AC1.2.1 미충족과 R-06 문서 불일치에 집중한다.

- [ ] Step 13 · US1.2 · R-05 Red. 실제 CLI가 호출하는 등록 관리 경계를 주입한 통합 시험에서 소유가 입증된 등록만 대상으로 확인, 신규 실행 중단, 결과 재관측을 검증한다. 비소유 등록, 모호한 상태, 유효 구성 불일치 및 관련 없는 등록은 무변경을 검증한다.
- [ ] Step 14 · US1.2 · R-05 Green 및 Refactor. 승인 U2-L01/L02에서 설치 인스턴스와 등록 소유·유효 구성의 근거를 대조한다. 확인된 범위와 승인된 구성에한해 신규 예약을 중단하고, 진행 중 작업 및 관련 없는 등록을 보존한다. 설치기에서 소유 근거를 만들어야 하나 승인 설계나 이슈 범위로 뒷받침되지 않는 경우 구현 전 감독자에게 전달한다. 공유 계약, 후속 업무 실행, 호스트 관리자 서비스를 변경하지 않는다.
- [ ] Step 15 · US1.1 및 US1.2 · R-06. 코드 요약·추적·CLI 안내를 실제 동작과 일치시킨다. 라운드별 수정 경로와 인도될 기존 파일의 소스 소유 범위를 엔진에 대조하고 U1 변경 여부를 검사한다. 승인 명령을 실행하고 독립 재검토를 받는다. 실제 Ubuntu 관리자 수명주기와 운영 CLI 경합은 현 증거로 충족 처리하지 않는다.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "tdd",
  "source": "team",
  "ordering": "각 검증 가능한 변경의 실패 테스트를 먼저 작성한 뒤, 해당 테스트를 통과하도록 구현합니다.",
  "scope": "classic",
  "test_strategy": "standard",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    },
    {
      "layer": "team",
      "text": "- **Methodology**: tdd\n- **Methodology evidence**: #11 인터뷰 Q2에서 A를 선택했습니다.\n- **Ordering**: 각 검증 가능한 변경의 실패 테스트를 먼저 작성한 뒤, 해당 테스트를 통과하도록 구현합니다.\n- U1 스키마와 독립 검증의 기준 및 변경 후 결과를 기록합니다. #11은 지원 밖 환경, 권한 부족, 재시도·동시성, 예약 중단, 유지 데이터 범위를 검증합니다. 합성 테스트와 실제 Ubuntu 실행 증거의 범위를 각각 기록합니다."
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
    "methodology": "tdd",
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
      "Data model / database behavior - Red: write the failing tests and record the failing command output.",
      "Data model / database behavior - Green: implement only enough behavior to pass.",
      "Data model / database behavior - Refactor: improve the implementation while tests stay green.",
      "Repository / data access - Red: write the failing tests and record the failing command output.",
      "Repository / data access - Green: implement only enough behavior to pass.",
      "Repository / data access - Refactor: improve the implementation while tests stay green.",
      "Business logic - Red: write the failing tests and record the failing command output.",
      "Business logic - Green: implement only enough behavior to pass.",
      "Business logic - Refactor: improve the implementation while tests stay green.",
      "API / endpoint - Red: write the failing tests and record the failing command output.",
      "API / endpoint - Green: implement only enough behavior to pass.",
      "API / endpoint - Refactor: improve the implementation while tests stay green.",
      "Frontend behavior - Red: write the failing tests and record the failing command output.",
      "Frontend behavior - Green: implement only enough behavior to pass.",
      "Frontend behavior - Refactor: improve the implementation while tests stay green.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:ff4a0f7327e5216cb365c8fa74c55b45960db2b7c5425d9b3fc55d3d1ac9be1e",
  "contract_sha256": "sha256:47eb7671b0fdf09a376377b6e869f40e77394765fcfd50c3b41c21ad333b4a14"
}
```
