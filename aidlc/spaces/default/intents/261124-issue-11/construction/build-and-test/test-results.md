# 검증 결과

단위 체크포인트 증명 `74da1647-58a4-42a0-963d-792a7b598d47`은 승인 명령 종료 0을 기록한다. Rust 19개, U1 18개에 실패가 없었다. Clippy, 포매터, 오프라인 릴리스 빌드, U1 계약 보존 검사도 통과했다.

| 대상 | 판정 | 근거 |
|---|---|---|
| 빌드와 U1 회귀 | Met | 승인 명령 종료 0 |
| 확인 범위 밖 등록 보존 | Not Met | 독립 코드 리뷰 R-01, 현재 서비스 단위 연계 동작의 범위를 강제하지 못함 |
| 제거 확인 값·부분 실패 복구·초기화 경합 | Not Met | 독립 코드 리뷰 R-02~R-04 |
| Ubuntu 관리자 설치·등록 변경·제거 | Unverified | 승인 명령에는 호스트 서비스 변경이 포함되지 않음 |

## Loop-Back Log

### Loop-back 1 — 2026-11-28

- Diagnosis: 합성 시험은 통과했으나 독립 검토에서 확인 범위 제어와 재시도·동시성의 중대한 결함이 확인됐다.
- Root-cause stage: Code Generation, u2-linux-agent, R-01~R-04.
- Planned fix: 승인된 설치 인스턴스와 실제 단위의 소유·유효 구성으로 범위를 묶고 연계 동작이나 변경은 무변경으로 거절한다. OS 변경 전에 고정 의도를 지속하고 재시도 시 관측과 대조한다. 초기화와 제거의 상태 확정을 직렬화하거나 설치 인스턴스 재확인으로 경합을 차단한다. 재현 회귀시험과 독립 재리뷰를 수행한다.
- Estimated impact: U2의 권한 경계, 확인 값 및 복구 코드·테스트의 집중 변경이며 U1 스키마 변경과 인프라 비용은 없다. 실제 관리자 환경의 시험 가능 여부는 별도이며 현재 미검증이다.

### 최초 수정 후 재검증

체크포인트 증명 `bb0aa50b-8c88-4569-8ff3-d7b28a1146b0`과 빌드 및 시험 단계에서 재실행한 승인 명령 모두 종료 0이다. Rust 22개, U1 18개, fmt·Clippy·오프라인 릴리스 빌드·U1 계약 보존 검사가 통과했다.

| 대상 | 판정 | 근거 |
|---|---|---|
| 소유권이 확인되지 않는 등록 보존 | Met (코드 및 합성 검증) | 독립 재검토가 이전 R-01~R-04를 해결로 표시했다. |
| FR1.1·AC1.2.1 확인된 예약의 신규 실행 중단 | Not Met | 독립 재검토 NOT-READY R-05. 실제 CLI는 어떤 등록이 있어도 제거를 보류한다. 도메인 대역 시험은 CLI 경로의 근거가 아니다. |
| 제거 범위 문서의 정확성 | Not Met | R-06. 사용 요약이 현재 CLI 동작보다 넓은 지원을 설명한다. |
| Ubuntu 관리자 수명주기와 운영 CLI 동시성 | Unverified | 호스트 서비스를 변경하지 않았다. 별도 프로세스 잠금 시험은 운영 경합 적격성 근거가 아니다. |
+
## 2026-12-25 수정 후 재검증

승인된 Construction Verification Command (exit 0):

```bash
PATH="$PWD/target/verify-rustup/toolchains/1.93.1-x86_64-unknown-linux-gnu/bin:$PATH" CARGO_HOME="$PWD/target/verify-cargo" CARGO_TARGET_DIR="$PWD/target/qualification-build" U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh
```

AI-DLC checkpoint proof `9261bdd2-a0c3-4bf0-86b1-dcfef37bb9e9`는 exit_code 0, verified true를 저장했다. fmt, Clippy `-D warnings`, locked offline release build, Rust library 22/22, C01 7/7, CLI 16/16, evidence-report 1/1, U1 18/18 및 preserved-contract check가 통과했다. CLI suite의 30초 timeout과 열린 readiness stream deadline도 각각 통과했다. 최초 격리 실행은 새 CARGO_HOME에 serde cache가 없어 exit 101이었고, `CARGO_HOME="$PWD/target/verify-cargo" cargo fetch --locked` 후 동일 승인 명령으로 재실행했다.

## Target Verification Matrix

| Target ID | Source | Expected | Actual / evidence | Owning stage | Verdict |
|---|---|---|---|---|---|
| AC1.1.1 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Test-support installed CLI covers install/init/run/stop and C01 rejection with synthetic state; supported Ubuntu was not executed. Preserve as GAP. | Code Generation | Unverified |
| AC1.1.2 | crates/u2-linux-agent/src/operation_control/host.rs | Verified product and environment behavior | Synthetic OS/UID checks pass; real supported/unsupported host and permission CLI matrix is not qualified. Preserve as GAP. | Code Generation | Unverified |
| AC1.1.3 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Synthetic installed CLI errors and data preservation are exercised; complete configuration/diagnostic/retry output matrix and supported host remain unverified. Preserve as GAP. | Code Generation | Unverified |
| AC1.1.4 | scripts/verify-u2-l01.sh | Implementation and verification evidence | The verification script runs locked fmt, Clippy, release build, Rust tests, U1 tests, and preserved-contract checks; its latest full run is recorded below after this revision. | Code Generation | Met |
| AC1.2.1 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Synthetic installed CLI stop/default-remove and data marker checks pass; unrelated registration and supported-Ubuntu behavior remain unqualified. Preserve as GAP. | Code Generation | Unverified |
| AC1.2.2 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Synthetic installed CLI normal and interrupted stop/remove preservation paths are exercised; real data/host qualification is absent. Preserve as GAP. | Code Generation | Unverified |
| AC1.2.3 | crates/u2-linux-agent/src/main.rs | Implementation and verification evidence | State/identity/readiness errors return UNKNOWN/BLOCKED and fail closed. | Code Generation | Met |
| AC1.2.4 | verification/u2-l01-evidence.json | Verified product and environment behavior | Synthetic lifecycle tests pass, but a controlled supported-Ubuntu installation/init/start/stop/remove qualification was not performed; the evidence report marks it NOT_QUALIFIED. | Code Generation | Unverified |
| NFR1.1 | crates/u2-linux-agent/tests/cli.rs | Implementation and verification evidence | tests/cli.rs::unknown_arguments_hide_secret_and_protected_reference_markers passes for distinct synthetic secret and protected-reference markers. | Code Generation | Met |
| NFR1.2 | crates/u2-linux-agent/src/operation_control/installation.rs | Implementation and verification evidence | host.rs::initialize_rejects_symbolic_link_and_non_private_root and process_controller.rs::broken_state_symlink_and_unsafe_history_permissions_block_removal pass; identity uncertainty returns UNKNOWN/BLOCKED. | Code Generation | Met |
| NFR5.1 | scripts/verify-u2-l01.sh | Implementation and verification evidence | The full verification command runs the Rust unit/integration suite and U1 preservation checks; installation.rs tests cover durable removal intent and interruption recovery. | Code Generation | Met |
| NFR5.2 | crates/u2-linux-agent/src/operation_control/installation.rs | Implementation and verification evidence | installation.rs::installation_lock_blocks_a_separate_process passes; tests/cli.rs::independent_controller_processes_serialize_start_and_stop_remove_races exercises separate controller processes. | Code Generation | Met |
| NFR5.3 | crates/u2-linux-agent/src/operation_control/installation.rs | Implementation and verification evidence | installation.rs::interruption_after_removal_keeps_durable_original_intent_and_data passes and confirms the original removal intent survives interruption. | Code Generation | Met |
| BR1.1 | crates/u2-linux-agent/src/main.rs | Implementation and verification evidence | main.rs routes manual run and stop to ProcessController; tests/cli.rs exercises worker startup, readiness, stop, and default removal with synthetic state. | Code Generation | Met |
| BR1.2 | crates/u2-linux-agent/src/operation_control/host.rs | Implementation and verification evidence | host.rs::administrator_is_required_but_systemd_is_not_a_prerequisite and the synthetic Ubuntu/version tests pass; no systemd setup is required. | Code Generation | Met |
| BR1.3 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Product CLI interleaving coverage exists, but the 2026-12-26 test-support run failed in fixture directory creation before `installed_cli_init_and_remove_interleaving_fails_busy_then_removes_confirmed_state` could complete. Preserve as GAP and failure. | Code Generation | Not Met |
| BR1.4 | crates/u2-linux-agent/src/operation_control/host.rs | Implementation and verification evidence | host.rs::initialize_is_repeatable_and_does_not_replace_preserved_data and initialization state checks pass with synthetic temporary paths. | Code Generation | Met |
| BR3.7 | crates/u2-linux-agent/src/main.rs | Implementation and verification evidence | tests/cli.rs::help_describes_both_removal_confirmation_and_data_boundary checks the user-facing CLI surface and data-preservation warning. | Code Generation | Met |
| BR3.8 | crates/u2-linux-agent/src/main.rs | Implementation and verification evidence | tests/cli.rs::data_deletion_is_not_part_of_installation_removal confirms delete-data is rejected without changing data. | Code Generation | Met |
| NFR11.1 | crates/u2-linux-agent/src/main.rs | Implementation and verification evidence | Safe Korean cause/action strings are returned for host and process errors; tests/cli.rs checks unknown argument output does not expose synthetic secret/reference markers. | Code Generation | Met |
| NFR11.2 | scripts/verify-u2-l01.sh | Implementation and verification evidence | tests/evidence_report.rs::evidence_report_distinguishes_synthetic_from_real_ubuntu_qualification passes and the verification script runs it. | Code Generation | Met |
| AC1.1.5 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Product CLI early-exit/retry passes under test-support; supported Ubuntu execution remains unverified. Preserve as GAP. | Code Generation | Unverified |
| AC1.1.6 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Product CLI run/run case passes in a separate verification run; init/remove case failed at fixture creation in the current test command. Preserve as GAP. | Code Generation | Not Met |
| AC1.2.6 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Never-started product install removal passes in synthetic fixtures; ambiguous current/history no-change has no complete product CLI evidence. Preserve as GAP. | Code Generation | Unverified |
| AC1.2.5 | crates/u2-linux-agent/tests/cli_fixture_root.rs | Verified product and environment behavior | Synthetic product CLI stop/remove interruption and retry cases are present; real PID/permission boundary remains unqualified. Preserve as GAP. | Code Generation | Unverified |
| NFR11.3 | crates/u2-linux-agent/tests/cli.rs | Implementation and verification evidence | Current-attempt readiness, pre-return exit, a worker that holds the readiness stream open, and 30-second child termination/reaping are exercised in tests/cli.rs. | Code Generation | Met |
| NFR11.4 | crates/u2-linux-agent/src/main.rs | Implementation and verification evidence | main.rs maps unknown identity/readiness state to a safe blocked error; process_controller.rs tests reject PENDING, broken symlink, and unsafe history state without successful removal. | Code Generation | Met |
| NFR11.5 | verification/u2-l01-evidence.json | Implementation and verification evidence | Structured report records the test host, architecture, effective UID, toolchain/dependency versions, commands, synthetic result, NOT_QUALIFIED real supported-Ubuntu state, limits, unrun conditions, and next confirmation; report fields are tested. | Code Generation | Met |
| NFR5.4 | crates/u2-linux-agent/src/operation_control/process_identity.rs | Verified product and environment behavior | Synthetic boot/start-time/executable tuple mismatch and verified pidfd signal paths are tested; actual PID reuse and permission-denied procfs/handle races remain unverified. | Code Generation | Unverified |
| NFR5.5 | crates/u2-linux-agent/tests/cli.rs | Implementation and verification evidence | tests/cli.rs::manual_worker_start_persists_readiness_and_stop_reacquires_identity verifies preserved data after stop/default removal; delete-data is rejected. | Code Generation | Met |
| NFR5.6 | crates/u2-linux-agent/src/contract_consumer.rs; tests/c01_release.rs; tests/cli_fixture_root.rs | Verified product and environment behavior | Product `run` invokes strict local C01 ContractConsumer before start/history writes; synthetic consumer and CLI rejection tests pass. The authoritative release manifest is absent, so runtime registry delivery remains unverified. Preserve as GAP. | Code Generation | Unverified |
| NFR5.7 | crates/u2-linux-agent/src/operation_control/process_controller.rs | Implementation and verification evidence | tests/cli.rs normal stop and interrupted stop-receipt recovery pass; stop requires the attempt-bound receipt and process absence after pidfd signaling. | Code Generation | Met |
| NFR5.8 | crates/u2-linux-agent/src/operation_control/process_controller.rs | Implementation and verification evidence | A monotonic 30-second deadline starts immediately after spawn; the open-stream worker test times out at 30.03 seconds and confirms child reaping. | Code Generation | Met |
| NFR5.9 | crates/u2-linux-agent/tests/cli.rs | Implementation and verification evidence | Synthetic data survives normal stop/default removal; interrupted stop receipt can be reconciled; data deletion is a separate rejected CLI request. | Code Generation | Met |
| BR1.5 | crates/u2-linux-agent/src/operation_control/process_controller.rs | Implementation and verification evidence | tests/cli.rs::manual_worker_stop_uses_pidfd_when_stop_socket_path_is_unavailable proves the pidfd signal path and attempt-bound receipt/absence checks. | Code Generation | Met |
| BR1.6 | crates/u2-linux-agent/src/operation_control/process_controller.rs | Implementation and verification evidence | Tests cover never-started, normal-stopped, PENDING/unknown, and confirmed FAILED history; ambiguous state stays blocked. | Code Generation | Met |
| BR1.7 | crates/u2-linux-agent/tests/cli.rs | Implementation and verification evidence | tests/cli.rs::manual_worker_start_persists_readiness_and_stop_reacquires_identity and data_deletion_is_not_part_of_installation_removal pass. | Code Generation | Met |
| BR1.8 | verification/u2-l01-evidence.json | Implementation and verification evidence | verification/u2-l01-evidence.json plus tests/evidence_report.rs distinguishes synthetic evidence, actual test host, NOT_QUALIFIED supported Ubuntu, and unrun conditions. | Code Generation | Met |

## Qualification boundary

13 GAP 상태를 유지한다. 실제 제품 `install/init/run/stop/remove` lifecycle 및 CLI interleavings, supported-Ubuntu qualification, PID reuse와 procfs/pidfd permission-denied 조건은 실행하지 않았다. Product runtime C01 ContractConsumer도 없다. 따라서 합성 검증은 이 항목들의 실제 동작을 대신하지 않으며, coverage report는 설정되어 있지 않다. systemd 등록/검증은 승인된 범위 밖이다.

## Build and Test 센서 결과 및 실패 경계 (2026-12-25)

공식 `bun .codex/tools/aidlc.ts engine sensor-traceability --stage build-and-test`는 `pass:false`를 반환했다. `cross-unit-traceability.md`에 출력 ID와 unit/파일, 상태 근거를 보존했다. 미포함은 FR1.1, NFR5, AC1.1.1, AC1.1.2, AC1.1.3, AC1.1.5, AC1.1.6, AC1.2.6, AC1.2.1, AC1.2.2, AC1.2.4, AC1.2.5다.

### 실패 분석과 변경 경계

- 원인은 기존 controller API 기반 synthetic test와 fixed-path product CLI 경계 사이의 통합 증거 부족이다. controller subprocess 테스트는 제품 CLI `install/init/run/stop/remove` 경쟁/중단을 실행하지 않는다.
- 보완 후보는 product CLI의 설치/데이터 root를 안전한 테스트 fixture로 주입할 설계 경계를 추가하고, 별도 product CLI 프로세스의 install/init/run/stop/remove, 정상 stop 뒤 remove, 미시작 remove, unknown state no-change 및 interruption/retry를 실행하는 것이다. 이 경계는 승인된 설계와 Step 10에 명시되지 않았다. 구현 변경 전 공식 Code Generation Plan/NFR 설계 변경과 새 Plan Approval이 필요하다.
- 영향: U2 product path와 CLI integration test의 변경, 새 승인 계획/보안 리뷰 및 추가 독립 review. Linux filesystem/process semantics는 temporary synthetic data로 검증 가능하나, 실제 privilege boundary/PID reuse 및 supported Ubuntu qualification은 격리된 실제 Ubuntu가 없으면 여전히 Unverified다. 실제 host install/remove 작업은 이번 작업에서 하지 않았다.
- NFR5.6 runtime C01 `ContractConsumer`도 approved plan Step 12의 test-only parse/digest 범위를 넘어선다. 이를 추가하려면 별도 plan approval이 필요하다. 승인 없이 우회 구현하지 않았다.
- 현재 traceability의 13 GAP은 Code Generation matrix에 ID별 구현 경로, 통과한 합성 증거와 부족한 경계를 각각 적었다. 기존 세 NOT-READY review 기록을 수정하지 않았다.

최신 검토의 기존 위험 표시는 감사 이력으로 보존한다. 이번 체크포인트 답변에서는 위험 수용을 별도로 결정하지 않았다.

### Loop-back 2 — 2026-11-28

- Diagnosis: 소유가 입증된 등록의 중단 경로도 제거되어 FR1.1·AC1.2.1이 미충족이다.
- Root-cause stage: Code Generation, u2-linux-agent, R-05·R-06.
- Planned fix: 승인된 U2의 등록 관측과 제거 범위에 맞춰 관리 대상과 설치 인스턴스의 소유 근거를 명시하고, CLI에서 확인된 대상의 신규 예약만 중단·재대조한다. 소유 불명과 구성 불일치는 계속 보류한다. 기존 설계에 설치 소유 근거의 생성 근거가 없다면 구현 전 감독자에게 보고한다. 소유가 확인된 등록의 CLI 통합 회귀와 관련 없는 등록 보존, 정확한 안내를 반영한다.
- Estimated impact: 설치/등록 어댑터, 제거 흐름, CLI 통합 시험의 집중 변경이며 직접 인프라 비용은 없다. 호스트 관리 부수효과 위험이 있으므로 격리 자료에서 우선 확인한다. 관리자 실환경 적격은 별도 증거가 필요하다.

### Loop-back 3 — 2026-12-25T19:22:20+09:00

- Diagnosis: 최신 독립 review NOT-READY R-08~R-12와 사용자 지정 13 trace GAP을 유지한다. R-10/R-11 구현 및 테스트는 보완됐지만, 별도 test-runner의 controller API 경합은 실제 제품 CLI `run`/`stop`/`remove` interleavings를 검증하지 않는다. 공식 build-and-test trace sensor도 12개 ID(FR1.1, NFR5, AC1.1.1, AC1.1.2, AC1.1.3, AC1.1.5, AC1.1.6, AC1.2.6, AC1.2.1, AC1.2.2, AC1.2.4, AC1.2.5)를 미포함으로 판정했다. NFR5.6의 product runtime C01 consumer는 기존 승인 Code Generation Plan Step 12에 없다.
- Root-cause stage: Code Generation, u2-linux-agent; R-08/R-09/R-12 및 NFR5.4/NFR5.6. R-10/R-11 수정된 구현은 기존 증거와 함께 유지한다.
- Planned fix: 먼저 fresh Code Generation Plan Approval에서 product runtime C01 consumer와 실제 product CLI process-interleaving test seam을 명시적으로 제안하고, 기존 approved design과 보안 경계에 맞는지 독립 검토한다. 승인 전에는 production code를 바꾸지 않는다. 계획 승인 후 confirmed failed-start의 retry/safe-remove cases, 30초 readiness read deadline cases, strict C01 fractional timestamp+schema/fixture digest checks, actual CLI start/stop/remove race tests를 실행하고 13개 GAP 각각에 실제 구현 및 검증 근거를 갱신한다. PID reuse/permission denial 및 real supported-Ubuntu evidence는 환경 확인 전 Unverified로 남긴다.
- Estimated impact: U2 CLI/process testability boundary 및 runtime C01 consumer가 포함될 수 있는 계획/구현/test/review 수정, 약 1–3 engineer-days, 직접 인프라/운영 비용 $0, 권한 경계와 고정 설치 경로 변경에 따른 중간–높은 회귀 위험. fresh Plan Approval 및 별도 reviewer verdict가 필요하며, supported-Ubuntu qualification은 별도 환경 필요.

## 2026-12-26 Build and Test 재실행

현재 Code Generation Plan Approval packet `787e5ebc`(human approval `83b280ad-e79a-4ffd-bf5e-6bf412ca042e`)은 엔진의 현재 fingerprint/source와 대조된 뒤 `Approve Plan`으로 기록됐다. 이번 Build and Test 동안 Code Generation 계획이나 단위 시험 지침은 편집하지 않았다. 해당 파일의 오래된 설명은 현재 엔진 승인 및 미체크 Step 14/15와 여전히 충돌한다. 이를 임의로 정리하지 않고 R-15로 유지한다.

| Command | Result |
|---|---|
| `cargo build --locked --offline -p garmin-training-agent --release` | 통과 |
| `cargo test --locked --offline -p garmin-training-agent --features test-support` | 실패: library 22개, C01 7개, CLI 16개는 통과했다. `tests/cli_fixture_root.rs::installed_cli_init_and_remove_interleaving_fails_busy_then_removes_confirmed_state`가 26행에서 실패했다. `fs::create_dir`가 `AlreadyExists`(errno 17)를 반환했다. fixture 경로는 process ID와 `SystemTime::now().as_nanos()`를 조합하며 독점적 고유성을 가정한다. |
| AI-DLC Construction Verification Command `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh` | 통과, 종료 0. checkpoint proof `8d398594-2a8f-49a7-b22a-55985865a30f`; library 22개, C01 7개, CLI 16개, fixture-root CLI 7개, runtime C01 consumer 5개, evidence-report 1개, U1 18개, fmt, Clippy `-D warnings`, release build, preserved-contract check 통과. 별도 통과 실행은 앞선 실패를 지우지 않는다. |

실패 원인은 Step 15 test-support 경로의 fixture 디렉터리 할당으로 한정된다. 후보 수정은 충돌 시 재시도하는 독점 임시 디렉터리 할당기를 사용하면서 canonical/private-root 검사와 production 고정 경로를 유지하는 것이다. 예상 영향은 1인일 미만, 직접 인프라·운영 비용 없음, fixture 설정에 한정된 낮은 위험이며 production 경로나 프로세스 동작은 바뀌지 않는다. 기존 `## Loop-Back Log`에 이미 세 항목이 있으므로 Code Generation 재실행에는 사람의 명시적 `Retry with fix` 선택과 엔진의 새 Plan Approval/리뷰 경로가 필요하다.

공식 `engine sensor-traceability --stage build-and-test` 결과는 FAIL이다. 미포함 상위 ID는 `FR1.1`, `NFR5`이며 인수 기준은 `AC1.1.1`, `AC1.1.2`, `AC1.1.3`, `AC1.1.5`, `AC1.1.6`, `AC1.2.6`, `AC1.2.1`, `AC1.2.2`, `AC1.2.4`, `AC1.2.5`다. Code Generation 추적성 산출물에는 계속 13개 GAP이 열려 있다. 위 AC 열 개와 `BR1.3`, `NFR5.4`, `NFR5.6`이다. Runtime C01 consumer는 합성 fixture 시험에서 통과했지만 권위 있는 release manifest 제공 여부는 미검증이다. PID 재사용, procfs/pidfd 권한 거부, 지원 Ubuntu 적격성 및 13개 추적성 GAP은 모두 미해결이다.

### Loop-back 4 — 2026-12-26

- Diagnosis: fixture root 생성이 `AlreadyExists`로 실패했다. 사람은 packet `1bd365c5`, approval `1d027b6e-7bb4-44c8-9f02-0eb38dacfe57`에서 원문 `[Answer]: 권장사항으로 진행해.`로 제시된 Retry with fix를 선택했다.
- Root-cause stage: Code Generation, u2-linux-agent, `tests/cli_fixture_root.rs`의 고유 경로 할당.
- Planned fix: 독점 임시 디렉터리 생성과 충돌 재시도를 계획하고 기존 private/canonical root 및 production 고정 경로 보안을 보존한다. R-15, 13 GAP, 지원 Ubuntu 및 authoritative manifest 미검증을 유지한다.
- Estimated impact: 1인일 미만, 직접 비용 없음, fixture 설정에 국한된 낮은 위험. 새 계획 승인과 독립 재검토 필요.

## Loop-back 4 이후 Build and Test 재실행

`cargo build --locked --offline -p garmin-training-agent --release` 및 `cargo test --locked --offline -p garmin-training-agent --features test-support`는 각각 종료 0이다. library 22, C01 7, CLI 16, fixture CLI 9, runtime consumer 5, evidence 1개가 통과했다. 승인 Construction Verification Command는 checkpoint proof `7c7a10d9-c79f-4585-a0ce-8b27e03d2d82`에서 종료 0이며 U1 18개와 계약 보존도 통과했다. 이전 `AlreadyExists` 실패는 위에 보존한다.

독립 `review-10.md`는 READY이나 R-15가 계속 적용되고, 새 R-16은 회귀 시험의 상위 임시 디렉터리 두 곳이 여전히 시각·PID 기반 단일 `create_dir`을 사용하여 충돌할 수 있다고 지적한다. 같은 fixture 테스트 파일의 독점 생성·재시도 수정은 승인 Step 17–18의 기술 범위와 부합한다. 다만 리뷰와 checkpoint 이후 source 수정은 해당 증거를 무효화하므로 이 Build and Test 단계에서 직접 수정하지 않았다. 공식 재작업 및 새로운 검증·리뷰가 필요하며 R-16은 열린 상태다. R-15의 계획·시험 지침 정렬은 승인된 파일의 지문을 바꾸므로 별도 공식 계획 변경 및 재승인이 필요하다.

공식 traceability sensor 재실행은 `pass:false`: FR1.1, NFR5 및 AC1.1.1, AC1.1.2, AC1.1.3, AC1.1.5, AC1.1.6, AC1.2.6, AC1.2.1, AC1.2.2, AC1.2.4, AC1.2.5 미포함. Code Generation의 기존 13 GAP과 지원 Ubuntu, 실제 PID reuse/권한 거부, authoritative C01 manifest의 미검증은 유지한다. 시험 통과는 전체 stage 성공이 아니다.
