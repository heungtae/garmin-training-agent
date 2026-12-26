# U2 L01 구현 계획

## Summary

- Builds: 수동 백그라운드 실행·중지·기본 제거, 설치별 프로세스 소유 증거, 30초 readiness 판정 및 자료 보존
- Touches: Cargo workspace, crates/u2-linux-agent, process lifecycle tests, issue-11 design and evidence
- Tests: current-attempt readiness, same-process liveness, pre-return exit race, persisted process identity after CLI restart, fail-closed stop/remove, runtime C01 consumer, and actual product CLI process interleavings against isolated test roots

## Loop-back 4 수정 계획 (승인 대기)

- [ ] Step 17 · US1.1/US1.2, BR1.3 · `tests/cli_fixture_root.rs`의 fixture root 생성 시 독점 `create_dir` 충돌을 안전하게 재시도한다. 기존 디렉터리를 사용하거나 삭제하지 않고 새로운 후보만 시도하며, 제한된 재시도 후 오류를 명확히 반환한다. private 0700, canonical root, symlink 거부와 test-support 전용 경계 및 고정 production 경로를 유지한다. 공유 계약과 제품 경로는 수정하지 않는다.
- [ ] Step 18 · 의도적으로 첫 후보를 이미 존재하게 하는 결정적 회귀 시험을 먼저 작성해 기존 실패를 확인하고, 수정 후 기존 디렉터리와 표식이 보존되고 새 root가 독점 생성되는지 확인한다. 실제 CLI init/remove 경합 시험 및 전체 승인 검증 명령을 재실행하고 실패 이력과 결과를 함께 기록한다.
- [ ] Step 19 · 새 attempt의 독립 리뷰를 받고 R-15의 승인 이력·계획 checkbox와 요약 간 불일치, 추적성 FAIL 및 13 GAP, 실제 지원 Ubuntu·PID reuse/권한 거부·authoritative C01 manifest 미검증을 근거와 함께 재검토한다. 증거 없이 해결 처리하지 않는다.

근거: Build and Test의 `cli_fixture_root.rs:26` `AlreadyExists` 실패와 packet `1bd365c5`의 사람 승인 `1d027b6e-7bb4-44c8-9f02-0eb38dacfe57` 원문 `[Answer]: 권장사항으로 진행해.`는 제시된 Retry with fix를 선택했다. 기존 세 loop-back과 실패 및 별도 통과 결과는 `../../build-and-test/test-results.md`에 보존한다. 이 재작업은 새 Plan Approval 전 구현하지 않는다.

[기능 명세](../functional-design/functional-spec.md), [NFR 설계](../nfr-design/traceability.json), [실행 환경 명세](../infrastructure-design/infrastructure-specification.md), [인도 계획](../../../inception/delivery-planning/bolt-plan.md)을 적용한다. L01은 일반 사용자 CLI가 시작하는 백그라운드 프로세스다. systemd 등록·검사·검증 및 목적별 예약은 구현 범위에서 제외하고, 실제 지원 Ubuntu qualification은 실환경 증거가 있을 때만 주장한다.

## Steps

- [ ] Step 1 · US1.1/US1.2 · Cargo workspace 및 unit-test runner를 확인하고 최초 Red 전에 `cargo test --locked -p garmin-training-agent`를 실행 가능하게 한다.
- [ ] Step 2 · US1.1/US1.2 · InstallationStore의 atomic state, install/attempt identity 저장 Red tests를 작성한다 (NFR5.1, NFR5.4, NFR5.5).
- [ ] Step 3 · US1.1/US1.2 · InstallationStore 구현 및 Refactor. 이전 유효본 보존, lock, atomic replacement와 owner-bound state를 구현한다.
- [ ] Step 4 · US1.1 · StartAttempt readiness Red tests: confirmed spawn, attempt binding, 30초 deadline, same-process liveness, 성공 반환 전 종료 우선 조건 (NFR11.3, NFR5.8).
- [ ] Step 5 · US1.1 · ProcessController 구현 및 Refactor: 단조 시계, current-attempt readiness, 반환 직전 liveness를 적용하고 timeout/early exit는 실패로 끝낸다.
- [ ] Step 6 · US1.2 · CLI restart 이후 persisted process identity와 pidfd race Red tests: boot ID, PID/start time, executable device/inode, PID reuse, replaced process와 권한/관측 실패 (NFR5.4, NFR11.4).
- [ ] Step 7 · US1.2 · ProcessIdentity 구현 및 Refactor: identity tuple과 readiness receipt를 저장하고 새 CLI가 pidfd 재획득 뒤 동일 identity를 재검증해야만 pidfd signal을 보내도록 한다.
- [ ] Step 8 · US1.2 · stop/remove Red tests: owned process normal-exit, never-started removal, unknown history/current state, overlapping CLI operations, interruption/retry와 data preservation (NFR5.2, NFR5.3, NFR5.7, NFR5.9).
- [ ] Step 9 · US1.2 · stop/remove 구현 및 Refactor: scope 안에서만 작동하고 증거가 모호하면 side effect 없이 `UNKNOWN/BLOCKED`로 보류한다.
- [ ] Step 10 · US1.1/US1.2 · CLI 통합 Red tests: safe errors, Korean causes/actions, secret/protected-reference zero exposure, retry and concurrency observations (NFR1.1, NFR1.2, NFR11.1, NFR11.2, NFR11.4).
- [ ] Step 11 · US1.1/US1.2 · CLI/storage 통합 구현 및 Refactor; NFR11.5 환경별 evidence fields를 제품/검증 결과에 분리한다.
- [ ] Step 12 · US1.1/US1.2 · C01 1.0.0 local strict parse/digest tests, separate from U1 preservation check. Rust fmt/lint/build/test and existing U1 regressions.
- [ ] Step 13 · US1.1/US1.2 · Update code summary, source manifest, traceability and evidence classifications. Do not claim real Ubuntu qualification without a concrete run.
- [ ] Step 14 · US1.1 · Implement the approved NFR Design `ContractConsumer` in U2 and call it on the product `run` path before spawning the background worker or writing a successful start attempt. It reads the C01 1.0.0 release manifest from the fixed local registry root (no network fetch), rejects unknown fields, unsupported versions, invalid release identity/timestamp, missing/duplicate/unknown C03–C08 entries, and non-canonical digest values, then hashes the exact local bytes for `common.schema.json`, C03–C08 schemas, and `tests/u1/contract-cases.json` and compares each declared digest. Resolve references only within the fixed registry root; reject missing files or path escape. Do not write or modify U1-owned contract files. On any consumer failure, return a safe cause/action, exit nonzero, and leave process state/history and application data unchanged; only a fully verified manifest permits the existing start flow. Preserve the U1 file-preservation check as separate evidence. Evidence: `crates/garmin-training-agent/src/contract_consumer.rs`, `tests/c01_release.rs`, and `tests/cli.rs`; `scripts/verify-u2-l01.sh` passed with 7 C01 and 16 CLI tests. The consumer ran against synthetic local fixtures; no authoritative release manifest is present.

Approval history: Portfolio question `197e2fe7` was answered with approval `887e1660-daf1-4102-9960-72d317404ba9`. The engine audit records `Approve Plan` at `2026-12-25T10:52:23Z`, with Approval Fingerprint `sha256:v3:e4ffd2733b02fc3a0afa509cc8edeaebb60a8b256738f5e4190a96b58443dbca` and Planned Source `c375a7d5686bb3b7c5cdd7e22cb0101946c5f8752620adf34db512f803f5d750`. The Portfolio approval packet identifies Steps 14 and 15 in the approved scope. The checkout retains the source fingerprint/listing, but not the complete approval-time plan text. The current pre-revision plan has fingerprint `sha256:v3:c5df8b600c3162c4fbf6c2ef899ae2d31774836fb83bec297c3a56aa0e2c976d` and Planned Source `1969ff7754bb1899f48ab124a62ac795b9a873df295312e14fa7f422c04cf6a2`; it is not the approval-time source. This Request Changes revision therefore needs a fresh Plan Approval before any further implementation. Step 14's present detail must not be represented as byte-for-byte preserved from the earlier approved plan. The release-manifest location remains an explicit dependency assumption to confirm against the fixed-local-registry delivery: `<registry-root>/release.json`. No authoritative release manifest or contract artifact is present in this checkout, so runtime artifact availability remains unverified. Synthetic fixtures do not qualify the supplied runtime registry or a supported Ubuntu installation.

- [ ] Step 15 · US1.1/US1.2 · Add a test-only fixture-root injection boundary to the actual product CLI path, then execute separate CLI processes against it for `install`, `init`, `run`, `stop`, and default `remove` interleavings. Route all product filesystem paths through one resolved path context. The production constructor keeps the existing fixed production paths and ignores test-root environment input. Only an opt-in, non-default `test-support` build feature may accept a test root; do not add a user-facing root option, and do not enable this feature in release/install artifacts. For tests, require a fresh private temporary root, canonicalize it once, reject symlinks/path escape, and ensure all state, executable and data operations remain under that root. Use controlled process barriers/failure points available only in test-support builds to reproduce concurrent start/init/remove, readiness-vs-early-exit, and stop/remove interruption/retry. Assert one owner-bound outcome, no unrelated signal, no false success, and unchanged protected markers after blocked or interrupted operations. Evidence: `crates/garmin-training-agent/src/paths.rs`, `tests/cli.rs`, and `scripts/verify-u2-l01.sh`; seven product-binary fixture-root tests and the full verification script passed. This does not qualify supported Ubuntu or the full real-host matrix.
- [ ] Step 16 · US1.1/US1.2 · Update traceability and evidence for every remaining GAP after Steps 14–15, recording test file/command/result or the exact missing environment observation. Keep all unknown and unsupported-environment findings unresolved; separate test-support synthetic evidence from real supported-Ubuntu qualification.

The Portfolio approval packet identifies Step 15's test-only fixture-root scope in the approved plan. The exact approval-time text is not retained, and the current plan source differs from the approved source recorded above; this current detailed boundary is part of the revised plan awaiting fresh Plan Approval. Its security impact is limited only if the feature is opt-in and absent from distributed builds, production path resolution remains fixed, and canonical-root containment is verified before every filesystem/process side effect. The test path must not relax process ownership evidence, data-preservation boundaries, secret redaction, or authorization checks. NFR1.1/NFR1.2/NFR5.4/NFR5.5/NFR11.5 and BR1.3 are direct review targets; NFR5.6 remains a separate runtime C01 consumer scope in Step 14. If these constraints cannot be implemented without changing approved NFR/functional design, stop before code and request that design change through AI-DLC.

자료의 원 소유 모듈·엔티티·공유 계약에 새 결정을 추가하지 않는다. 계획상 확인한 리뷰 위험은 구현·검증 시 상태 관측, 추적 및 보존 증거로 다룬다. 목적별 업무 실행 및 외부 서비스 연동은 후속 범위다.

## 이전 이력

[실패 기록](../../build-and-test/test-results.md), 기존 R-01~R-15 검토와 과거 계획은 AI-DLC review/audit 및 build evidence에 원형대로 보존한다. 그 과거 단계들은 현재 구현할 작업이 아니다. Steps 1–13의 체크 상태는 이전 attempt 기록이며, Portfolio 승인 packet `197e2fe7`은 Step 14/15 범위를 포함했다. Step 14/15 체크는 현재 구현·합성 시험 산출물로 완료를 표시하며, 그 자체로 실제 Ubuntu qualification이나 모든 GAP 해소를 뜻하지 않는다. 기존 approval fingerprint/source와 현재 계획은 다르므로 이 수정본은 fresh Plan Approval 전까지 승인된 계획으로 간주하지 않는다. Step 16은 남은 증거·추적성 정리 단계로 미완료다.

## 변경 영향 및 미해결 GAP 보존

이 수정본은 새 Plan Approval 전까지 추가 구현을 허가하지 않는다. 이전 구현 기록에는 Step 14의 runtime C01 consumer와 Step 15의 test-only CLI path seam에 대한 코드·합성 시험이 있다. 이 기록은 새 계획의 승인을 대신하지 않으며, `test-results.md`가 지적한 당시의 안전한 root injection 경계 부재 및 실제 제품 CLI interleaving 증거 공백도 지우지 않는다. 아래 GAP 표는 완전한 제품/환경 근거가 확보되지 않은 항목을 계속 열린 상태로 둔다.

Review-05의 validation 요약이 강조한 5개 GAP (`AC1.2.4`, `AC1.2.5`, `BR1.3`, `NFR5.4`, `NFR5.6`)을 별도로 보존한다. 현재 `traceability.json`에는 13개 GAP (`AC1.1.1`, `AC1.1.2`, `AC1.1.3`, `AC1.1.5`, `AC1.1.6`, `AC1.2.1`, `AC1.2.2`, `AC1.2.4`, `AC1.2.5`, `AC1.2.6`, `BR1.3`, `NFR5.4`, `NFR5.6`)가 기록되어 있어 두 evidence source의 count 불일치를 임의로 정규화하지 않는다. 계획 승인이나 합성 테스트 통과만으로 어떤 GAP도 해소하지 않는다.

| GAP | Step 15/14에서 만들 증거 | 남겨둘 미검증 조건 |
|---|---|---|
| AC1.1.1 | test-support 실제 CLI install/init/run 및 준비 성공/실패 경로 | 설치·실행의 지원 Ubuntu 실환경 qualification |
| AC1.1.2 | test-support의 지원/미지원 OS와 권한 오류 CLI 시험 | 실제 지원 OS/권한 조합 적격성 |
| AC1.1.3 | CLI 정상·오류·재시도 및 보존 표식 비교 | 운영 환경의 전체 설정·진단 표면 검증 |
| AC1.1.5 | 실제 CLI child의 readiness와 조기 종료 경합 | 실제 지원 Ubuntu에서의 프로세스 동작 qualification |
| AC1.1.6 | 별도 CLI 프로세스 간 init/run 직렬화 경합 | 지원 OS별 lock/permission qualification |
| AC1.2.1 | CLI stop 및 default-remove interleaving | 실제 지원 Ubuntu에서의 종단 stop/remove qualification |
| AC1.2.2 | interrupted remove 뒤 합성 보존 marker 대조 | 실제 사용자 데이터에 대한 시험은 수행하지 않음; 그 경계의 실환경 동작도 검증 전까지 미검증 |
| AC1.2.4 | OS/profile report와 미지원 환경 차단 시험 | 지원 Ubuntu 매트릭스 실실행 미검증 |
| AC1.2.5 | 별도 제품 CLI의 concurrent stop/remove 및 interruption/retry | PID 재사용과 OS 권한 거부의 실제 호스트 qualification |
| AC1.2.6 | never-started remove 및 unknown history/current-state no-change | process history/identity ambiguity의 실제 환경 재현 |
| BR1.3 | init/start/stop/remove의 단일-install 직렬화 interleaving | 지원 OS별 파일 lock 동작과 실제 호스트 장애 시험 |
| NFR5.4 | 재시작된 CLI가 persisted identity를 확인하는 시험 | 실제 PID reuse, procfs/pidfd permission-denial qualification |
| NFR5.6 | Step 14의 제품 runtime C01 strict parse/release digest 호출 증거 | 고정 registry 및 release manifest가 제공 환경에 배치됐는지 미확인 |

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


