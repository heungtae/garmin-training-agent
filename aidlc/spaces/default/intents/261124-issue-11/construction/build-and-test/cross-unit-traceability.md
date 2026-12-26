# 교차 단위 추적 — 2026-12-25

## 판정

`bun .codex/tools/aidlc.ts engine sensor-traceability --stage build-and-test` 결과: **FAIL**. 자동 엔진 결과가 드러낸 미포함 ID는 FR1.1, NFR5, AC1.1.1, AC1.1.2, AC1.1.3, AC1.1.5, AC1.1.6, AC1.2.6, AC1.2.1, AC1.2.2, AC1.2.4, AC1.2.5다. 이 목록은 통과로 바꾸지 않는다.

## ID별 단위/파일 추적

| ID | 단위 / 소유 단계 | 파일 및 근거 | 결과 |
|---|---|---|---|
| FR1.1 | u2-linux-agent / Code Generation | U2 traceability에 연결된 AC1.1.x, AC1.2.x 행. 아래 10개 AC가 GAP이다. | Uncovered |
| NFR1 | u2-linux-agent / Code Generation | NFR1.1 → `crates/u2-linux-agent/tests/cli.rs`; NFR1.2 → `crates/u2-linux-agent/src/operation_control/installation.rs` | Covered |
| NFR5 | u2-linux-agent / Code Generation | NFR5.4 → `crates/u2-linux-agent/src/operation_control/process_identity.rs`; NFR5.6 → `crates/u2-linux-agent/tests/c01_release.rs`; 두 행은 제품/환경 GAP이다. 나머지 NFR5 행은 U2 traceability를 참조한다. | Uncovered |
| NFR11 | u2-linux-agent / Code Generation | NFR11.1 → `crates/u2-linux-agent/src/main.rs`; NFR11.2 → `scripts/verify-u2-l01.sh`; NFR11.3 → `crates/u2-linux-agent/tests/cli.rs`; NFR11.4 → `crates/u2-linux-agent/src/main.rs`; NFR11.5 → `verification/u2-l01-evidence.json` | Covered |
| AC1.1.1 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/src/main.rs`; product install/init/run CLI 통합 미실행 | Uncovered |
| AC1.1.2 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/src/operation_control/host.rs`; 실제 지원/비지원 host CLI 결과 미실행 | Uncovered |
| AC1.1.3 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/tests/cli.rs`; 전체 output/log/retry/diagnostic 조합 및 기존 설정 보존 CLI 시험 부족 | Uncovered |
| AC1.1.4 | u2-linux-agent / Code Generation | `scripts/verify-u2-l01.sh`, `verification/u2-l01-evidence.json` | Built |
| AC1.1.5 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/tests/cli.rs`; controller 합성 race는 통과했지만 제품 run CLI 경계 미실행 | Uncovered |
| AC1.1.6 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/tests/cli.rs`; controller subprocess race와 제품 CLI/init interleavings 미동일 | Uncovered |
| AC1.2.6 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/src/operation_control/process_controller.rs`; safe predicate 검증, 실제 default-remove CLI 결과 미실행 | Uncovered |
| AC1.2.1 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/src/operation_control/process_controller.rs`; pidfd signal 합성 시험 통과, 실제 product stop/remove 통합 미실행 | Uncovered |
| AC1.2.2 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/src/operation_control/installation.rs`; 저장 의도/중단 단위시험 통과, 전체 product remove/data comparison 미실행 | Uncovered |
| AC1.2.3 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/src/main.rs`, `crates/u2-linux-agent/src/operation_control/process_controller.rs` | Built |
| AC1.2.4 | u2-linux-agent / Code Generation | `verification/u2-l01-evidence.json`; 실제 supported-Ubuntu qualification 없음 | Uncovered |
| AC1.2.5 | u2-linux-agent / Code Generation | `crates/u2-linux-agent/tests/cli.rs`; 제품 CLI 동시/중단/재시도 경합 미실행 | Uncovered |

## 확인된 검증 명령

- `PATH="$PWD/target/verify-rustup/toolchains/1.93.1-x86_64-unknown-linux-gnu/bin:$PATH" CARGO_HOME="$PWD/target/verify-cargo" CARGO_TARGET_DIR="$PWD/target/qualification-build" U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh` — checkpoint proof `9261bdd2-a0c3-4bf0-86b1-dcfef37bb9e9`, exit 0.
- Rust 22, C01 7, CLI 16, evidence-report 1, U1 18 tests 및 U1 preserved-contract check 통과. 이 합성 결과는 위 Uncovered ID의 제품/호스트 범위를 충족시키지 않는다.

## 2026-12-26 현행 확인

재실행한 공식 sensor 출력도 `pass:false`이며 미포함은 `FR1.1`, `NFR5`, `AC1.1.1`, `AC1.1.2`, `AC1.1.3`, `AC1.1.5`, `AC1.1.6`, `AC1.2.6`, `AC1.2.1`, `AC1.2.2`, `AC1.2.4`, `AC1.2.5`다. Code Generation의 ID별 traceability GAP 목록은 다음 13개이며, 이 보고에서 해소로 변경하지 않는다.

| 미해결 ID | 현재 증거 | 남은 조건 |
|---|---|---|
| AC1.1.1 | test-support 실제 설치 CLI의 install/init/run/stop과 C01 거부 경로 | 지원 Ubuntu 제품 lifecycle qualification |
| AC1.1.2 | 합성 OS/UID 경계 테스트 | 실제 지원/미지원 OS·권한 CLI 매트릭스 |
| AC1.1.3 | 합성 오류·자료 보존 CLI 테스트 | 전체 설정/진단/재시도 표면 및 지원 호스트 evidence |
| AC1.1.5 | early-exit/retry 및 readiness 통제 테스트 | 지원 Ubuntu에서의 실제 process/readiness qualification |
| AC1.1.6 | product CLI run/run 및 init/remove interleaving 경로 | 현 Build and Test run에서 init/remove fixture 생성 실패, 안정적인 실행 증거 필요 |
| AC1.2.1 | 합성 product CLI stop/default-remove와 data marker | 지원 호스트·관련 없는 등록 보존 범위 qualification |
| AC1.2.2 | 합성 normal/interrupted stop/remove 보존 경로 | 실제 사용자 자료 경계의 qualification |
| AC1.2.4 | `verification/u2-l01-evidence.json`가 실제 지원 Ubuntu를 NOT_QUALIFIED로 분류 | 지원 Ubuntu 실실행 증거 |
| AC1.2.5 | 합성 product CLI stop/remove retry 및 controller identity test | 실제 PID 재사용·procfs/pidfd 권한 거부·지원 host qualification |
| AC1.2.6 | 합성 product CLI never-started install 제거, controller의 ambiguous-state 차단 | product CLI에서 unknown history/current-state no-change 직접 증명 |
| BR1.3 | 별도 product CLI 경합 테스트가 있으나 현재 통합 실행 한 건이 fixture 초기화에서 실패 | 안정적인 fixture isolation 뒤 성공한 실제 CLI interleaving run |
| NFR5.4 | 합성 persisted identity tuple/pidfd 검증 | 실제 PID reuse 및 procfs/pidfd permission-denied host qualification |
| NFR5.6 | runtime C01 consumer가 `run` 전 manifest/digest를 확인하며 합성 시험 통과 | 정식 authoritative release manifest/registry 전달 확인 |

최근 full verification command는 checkpoint proof `8d398594-2a8f-49a7-b22a-55985865a30f`에서 exit 0으로 기록됐지만, 별도 Build and Test 명령 `cargo test --locked --offline -p garmin-training-agent --features test-support`는 fixture-root 테스트 하나에서 실패했다. 두 증거를 구분한다.

