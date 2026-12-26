## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-25T11:15:43Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Critical | crates/u2-linux-agent/src/operation_control/systemd.rs > observe_unit 및 block_new_runs | 관리자 제거가 고정 이름·FragmentPath·Triggers만으로 타이머를 관리 대상으로 간주하고 `disable --now`를 실행한다. 설치 코드는 이 등록의 소유 근거를 만들지 않으며 실제 unit과 drop-in 내용도 검사하지 않는다. systemd의 `Also=` 비활성화 범위가 연결된 등록으로 확대될 수 있어 사용자 확인 대상 밖에 변경이 생길 수 있다. | 소유 및 유효 구성 근거가 확인된 등록만 변경한다. 실제 OS 작업의 변경 대상이 확인된 타이머로 제한되는지 검증하고, 관련 없는 unit 또는 추가 연계 동작이 발견되면 무변경으로 보류하는 회귀 시험을 추가한다. | Resolved (reviewer) |
| R-02 | Major | crates/u2-linux-agent/src/main.rs > remove_installed 및 scope_token | 확인 값에 바이너리 유무와 타이머 상태 유형만 포함된다. 미리보기 후 바이너리가 재설치되거나 같은 이름·상태의 등록이 바뀌어도 확인 값이 같다. 확인된 인스턴스가 아닌 현재 관측으로 새 요청을 구성해 적용한다. | 확인 값을 설치 인스턴스와 승인 범위의 실제 등록 식별 정보에 결합한다. 이전 미리보기 이후 동일 상태 유형의 대상 교체가 발생하면 아무것도 변경하기 전에 다시 확인하게 한다. | Resolved (reviewer) |
| R-03 | Major | crates/u2-linux-agent/src/main.rs > remove_installed 및 crates/u2-linux-agent/src/operation_control.rs > remove | 확인 범위와 부분 효과가 메모리에만 있다. 첫 타이머에 효과가 적용된 뒤 다음 관측이나 중단이 실패하면 동일 오류를 반환하고 어떤 범위가 이미 처리됐는지 알려주지 않는다. 프로세스 중단 후에도 원 확인 범위와 현재 등록 결과를 비교할 수 없어 승인된 L01의 복구 근거가 남지 않는다. | 고정 범위의 의도를 OS 변경 전에 기록하고, 부분 적용이나 중단 뒤 관측 결과를 원 의도와 대조한다. 적용·미완료·미확인 범위를 안전하게 안내하고 중단 전후 재시도 회귀 시험을 추가한다. | Resolved (reviewer) |
| R-04 | Major | crates/u2-linux-agent/src/main.rs > runtime 및 remove_installed | 설치·제거는 관리자 디렉터리를 잠그지만 초기화는 다른 데이터 디렉터리만 잠근다. 초기화가 설치 확인을 끝낸 뒤 제거가 바이너리를 지우고, 초기화는 그 뒤 상태를 쓰고 성공할 수 있다. 기존 테스트는 초기화끼리 경쟁하는 경우만 다룬다. | 관리 작업과 일반 사용자 초기화의 상태 변경이 서로 직렬화되게 하거나, 동일 설치 인스턴스인지 상태 확정 시 검증해 제거와 경합한 초기화의 성공을 차단한다. 별도 프로세스의 제거·초기화 중첩을 검증한다. | Resolved (reviewer) |
| R-05 | Critical | crates/u2-linux-agent/src/operation_control/systemd.rs > Systemd::observe·block_new_runs 및 crates/u2-linux-agent/src/main.rs > inspect_removal_scope | 실행 파일만 있는 설치는 제거할 수 있다. 타이머나 서비스가 하나라도 존재하면 실제 CLI는 제거를 항상 보류하며, 소유 범위가 확인된 등록의 신규 실행을 중단하는 실행 경로가 없다. FR1.1·AC1.2.1과 승인 구현 계획은 이 경로를 요구한다. 기존 대역 시험은 실제 CLI가 호출하지 않는 일반화된 제거 함수를 테스트한다. | 기존 설계에 따라 L01이 소유 및 구성 근거를 확인할 수 있는 등록만 대상으로 삼고, 확인된 범위의 신규 실행을 차단하는 실제 CLI 경로를 구현·검증한다. 소유나 영향이 미확인이면 계속 보류한다. 해당 경로를 후속 범위로 바꾸는 경우 명시적인 범위 결정을 받고 인수 근거를 갱신한다. | Accepted risk |
| R-06 | Minor | aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/code-summary.md > 사용 및 안전 경계 | 앞부분은 기본 제거가 두 제품 타이머의 신규 실행을 중단한다고 설명하지만, 재진입 설명과 현재 CLI는 읽기 전용 관측만 수행한다. | 현재 코드에 맞춰 사용 설명과 추적 증거를 정리한다. 공통 함수 대역의 등록 중단과 현재 CLI의 보류 결과를 구분한다. | Accepted risk |
| R-07 | Major | aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/code-generation-plan.md > Step 7 and crates/u2-linux-agent/src/operation_control/process_controller.rs > stop | The stop path opens and verifies a pidfd but never sends a signal through it; it drops the handle after issuing an attempt-bound Unix socket request. The approved security design and Step 7 require `pidfd_send_signal`, so the implementation does not yet meet its approved process-control contract. | Use the revalidated pidfd for the approved stop signal while retaining attempt-bound acknowledgement and normal-exit/absence checks, or obtain a formal approved change to that contract and update its traceability. | Resolved (reviewer) |
| R-08 | Major | aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/code-generation-plan.md > Step 12 and unit-test-instructions.md > C01 | The plan and test instructions require local strict C01 1.0.0 parse and release-digest tests separate from U1 preservation, but the current implementation and evidence contain only the U1 preservation check; the code summary explicitly says there is no U2 runtime consumer evidence. | Add the planned strict C01 parse and digest verification with local test fixtures, or obtain an approved plan change and record the resulting C01 scope and traceability. | Resolved (reviewer) |
| R-09 | Major | aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/traceability.json > AC1.1.5, AC1.1.6, AC1.2.5 | The required start-exit/readiness race, same-install concurrent operations, and stop/remove interruption races remain GAP. The tests cover a readiness decision helper and a successful single worker start/stop, but do not exercise these process/CLI races end to end. | Add controlled worker and separate-CLI tests for early exit versus readiness, duplicate/concurrent start-stop-remove, and interrupted transitions; assert no false success, unrelated signal, or data loss. | Resolved (reviewer) |
| R-10 | Major | crates/u2-linux-agent/src/operation_control/process_controller.rs > `start` lines 90–111 and readiness failure returns | `start` writes `PENDING` before spawning. Spawn errors and readiness failures return without recording a terminal failed attempt. A later start calls `removal_is_safe`, which rejects `PENDING`, and removal also blocks, so a known failed attempt can permanently prevent retry or cleanup. The timeout test removes its temporary directory and does not check this follow-up behavior. | Persist a terminal failed state when this controller has confirmed the child was never spawned or was stopped and reaped; retain `PENDING` only when process state is genuinely unknown. Add a test that retries or safely removes after a confirmed timeout or early exit. | Resolved (reviewer) |
| R-11 | Major | crates/u2-linux-agent/src/operation_control/process_controller.rs > `start` lines 128–145 | The accepted readiness stream is blocking and `read_to_string` waits for EOF. The 30-second deadline is checked only before accept, so a worker that connects and leaves the stream open can block `start` past NFR11.3's deadline indefinitely. | Bound receipt reads by the remaining deadline or use a bounded framed receipt; test a worker that connects without closing and confirm timeout cleanup occurs by the deadline. | Resolved (reviewer) |
| R-12 | Major | crates/u2-linux-agent/tests/c01_release.rs > `parse_release` and C01 fixture assertions | NFR5.6 requires an actual U2 C01 consumer that strictly parses release data and checks release digests. The current C01 parser and digest checks live only in the integration test; there is no product path that consumes C01. The traceability row correctly remains GAP. | Add the planned runtime C01 consumer and verify it against the local C01 fixture and digest inputs, or keep the Unit blocked until the consumer requirement has an approved disposition. | Resolved (reviewer) |
| R-13 | Major | crates/u2-linux-agent/tests/evidence_report.rs > `evidence_report_distinguishes_synthetic_from_real_ubuntu_qualification` | 계획에서 지정한 `cargo test --locked -p garmin-training-agent`가 실패한다. assertion은 `evidence.notRun` 길이를 5로 기대하지만 현재 `verification/u2-l01-evidence.json`에는 6개 항목이 있어 `left: 6`, `right: 5`로 종료한다. 뒤이어 나올 테스트는 실제 Rust/C01/CLI 결과가 각각 22/6/16인데 예전 21/4/11을 기대하므로, 첫 assertion만 고쳐도 증거 보고서 검사가 계속 실패할 가능성이 높다. | 현재 evidence JSON에 기록한 분류 및 테스트 결과와 일치하도록 report assertions를 갱신하고, 동일한 계획 지정 명령 전체가 성공하는지 다시 실행한다. | Resolved (reviewer) |
| R-14 | Major | aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/unit-test-instructions.md > C01 ContractConsumer and Actual CLI race boundary | Both sections still label the approved Step 14/15 work as proposed and instruct implementation only after another Plan Approval. The only exact unit command shown is `cargo test --locked -p garmin-training-agent`, which does not compile or run `cli_fixture_root.rs` or the runtime consumer tests because they require `test-support`. This conflicts with the approved scope and makes the documented test entry point omit the new evidence. | Update the unit test instructions to reflect the current approval and give the exact command that runs the test-support consumer and installed-CLI tests; keep the production/release build command feature-free. | New |

> R-01 Earlier decision: Accepted risk

> R-02 Earlier decision: Accepted risk

> R-03 Earlier decision: Accepted risk

> R-04 Earlier decision: Accepted risk

> R-08 Reviewer note: U2 now has a strict runtime consumer and local digest tests; the product `run` path checks C01 before start-history writes. The authoritative release manifest remains absent and is accurately left as a qualification gap.

> R-09 Reviewer note: Installed CLI tests now cover early worker exit and retry, run/run and init/remove contention, and interrupted stop/remove with stop retry and data preservation. Supported-Ubuntu and PID/permission qualification remain separate.

> R-12 Reviewer note: `run` invokes the C01 consumer and the tests cover exact bytes, malformed/unknown manifest data, missing or changed files, and symlinked artifacts. Actual registry delivery is not claimed.

> R-13 Reviewer note: I independently ran the recorded verification script successfully; current evidence-report assertions pass with the recorded counts.

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh` | PASS; fmt, Clippy with warnings denied, default release build, 22 library, 7 C01, 16 CLI, 7 fixture-root CLI, 5 runtime consumer, 1 evidence-report, 18 U1 tests, and preserved-contract check | The recorded synthetic implementation checks are reproducible. The command does not establish supported-Ubuntu qualification or availability of the real C01 release manifest. |

### Summary

The runtime C01 boundary and test-only CLI fixture boundary are implemented and the recorded synthetic tests pass. The unit test instructions need a small correction; all 13 traceability GAPs, the separate five-item Review-05 summary, the missing authoritative manifest, and real supported-Ubuntu NOT_QUALIFIED status remain as documented.
