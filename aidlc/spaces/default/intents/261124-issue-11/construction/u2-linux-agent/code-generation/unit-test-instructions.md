# U2 L01 단위 시험 지침

## Loop-back 4 시험 계획 (승인 대기)

fixture root의 첫 후보 충돌을 결정적으로 주입하는 테스트를 먼저 작성해 실패를 관찰한다. 수정 후 기존 디렉터리 및 표식의 무변경, 새 private root의 독점 생성과 충돌 재시도 한도 및 오류 처리를 확인한다. `cargo test --locked --offline -p garmin-training-agent --features test-support --test cli_fixture_root`와 아래 전체 승인 검증 명령을 실행한다. 기존 실패를 보존하고 테스트 결과를 별도로 기록한다. 실제 Ubuntu·PID reuse/권한 거부·authoritative manifest와 13 GAP, R-15는 추가 증거 없이는 미해결이다.

Cargo 내장 unit/integration tests를 사용한다. 최초 Red 전에 runner와 workspace package를 확인한다.

## 승인 이력 및 현재 계획 상태

Portfolio packet `197e2fe7` 승인 `887e1660-daf1-4102-9960-72d317404ba9`은 Step 14/15 범위를 포함한 개정 계획을 승인했다. 엔진 감사의 당시 값은 Approval Fingerprint `sha256:v3:e4ffd2733b02fc3a0afa509cc8edeaebb60a8b256738f5e4190a96b58443dbca`, Planned Source `c375a7d5686bb3b7c5cdd7e22cb0101946c5f8752620adf34db512f803f5d750`이다. 현재 계획은 다른 fingerprint/source를 가지며 승인 당시의 완전한 파일 내용은 보존되어 있지 않다. 따라서 아래 지침은 현재 수정 계획의 시험 범위를 설명하며, 엔진의 새 Plan Approval 전에 추가 구현을 허가하지 않는다. 기존 실행 증거는 과거 결과로만 취급하고, 열린 GAP을 완료로 바꾸지 않는다.

```bash
cargo test --locked --offline -p garmin-training-agent --features test-support
```

이 명령은 Rust 단위/통합 시험과 test-support 전용 실제 제품 CLI 및 runtime C01 통합 시험을 함께 실행한다. `test-support`는 기본 기능이 아니며 release 모드에서는 compile-time guard가 활성화를 거부한다. 배포 빌드는 아래처럼 feature 없이 실행한다.

2026-12-26 Build and Test artifact reuse packet `issue-11-build-test-artifact-reuse-20261226`은 사람 승인 `ef59f8c1-e876-4223-8fcf-b98320da6e43`을 받았고, 원문 `[Answer]: 권장사항으로 진행해.`는 제시된 Modify 권장안으로 기록됐다. 기존 검증 증거를 보존하면서 계획·지침·추적을 그 증거와 일치시키라는 변경이다. Code Generation plan의 Step 14/15 구현 증거는 아래 검증에서 재확인했으며, 현재 plan revision은 별도 새 Plan Approval과 독립 검토 전까지 구현 권한으로 간주하지 않는다. R-15는 그 검토에서 일치 여부가 확인될 때까지 미해결이다.

최근 승인 검증 명령은 `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh`이며 종료 코드 0이다. 결과에는 Rust library 22, C01 7, CLI 16, evidence-report 1, U1 18 테스트, fmt, Clippy `-D warnings`, locked offline release build 및 preserved-contract check 통과가 포함된다. 이 결과는 합성 test-support 및 현재 checkout의 증거다. 실제 지원 Ubuntu, authoritative release manifest, 실제 PID 재사용/권한 거부 qualification은 검증하지 않았다.

```bash
cargo build --locked --offline -p garmin-training-agent --release
```

전체 승인 검증(U1 regression과 preserved-contract check 포함):

```bash
U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh
```

활성 scope는 classic, strategy는 standard, methodology는 TDD다. 실제 행위가 있는 구성 요소당 5~8개 테스트를 계획하고 key boundaries에는 integration tests를 둔다. 기존 테스트를 통과시키며 정의된 target을 낮추지 않는다.

## 필수 경계 시험

- StartAttempt: confirmed spawn 기준 30초 내 current attempt readiness, 같은 process liveness, signal/exit/due-deadline race에서 성공 전 종료 우선 판정 (NFR11.3, NFR5.8).
- Persisted ProcessIdentity: CLI 재시작 뒤 boot ID, PID/start time, executable device/inode, install/attempt binding 일치와 pidfd 재획득·재검증·signal 순서 (NFR5.4).
- Negative identity: PID reuse, 다른 실행 파일, 재부팅 뒤 stale evidence, 접근 거부, procfs/handle 미확인 시 kill/remove side effect 0 및 `UNKNOWN/BLOCKED` (NFR1.2, NFR5.4, NFR11.4).
- Stop/remove: 정상 종료와 부재 확인, never-started 설치 기본 제거, 불명 이력/current state 보류, 중단 후 재대조, 기존 합성 데이터 보존 (NFR5.3, NFR5.7, NFR5.9).
- Secret and output: secret/protected-reference 합성 표식의 CLI·오류·로그·진단 출력 0건, 안전한 cause/action 표시 (NFR1.1, NFR11.1, NFR11.2).
- Environment evidence: 합성·통제, 실제 지원 Ubuntu, 미실행/미검증 결과를 분리하고 OS/버전/권한/실행 명령/한계를 기록 (NFR11.5).
- C01 `ContractConsumer` (approved Step 14): test the actual U2 product `run` dispatch path, not only a test helper. With a temporary fixed registry root and synthetic manifest/contract files, prove a valid C01 1.0.0 release verifies and permits worker spawn; unknown fields, wrong version, invalid/duplicate/missing C03–C08 entries, malformed timestamp/digests, missing files, path escape, and changed bytes fail closed before spawn and before successful attempt/history writes. Assert nonzero exit with safe cause/action, zero secret/protected-reference markers, and unchanged process state/data on every rejected release. Hash exact bytes for common schema, C03–C08 schemas, and the shared contract-cases fixture. No network access and no mutation of U1-owned files. Keep `check_preserved_contracts.py` as distinct U1 preservation evidence; neither that check nor synthetic consumer tests establish supplied-registry or supported-Ubuntu qualification.
- Actual CLI race boundary (approved Step 15): run the real binary's separate `install`, `init`, `run`, `stop`, and `remove` commands using an opt-in `test-support` feature and a freshly created private temp root. Production/default builds must have no environment or command-line route to replace production paths; test-support must not be enabled or shipped by release/install commands. Verify canonical root containment, symlink/path traversal rejection, and zero filesystem/process side effects outside the fixture. Use test-only interprocess barriers to force each concurrent/interrupted transition; assert the product CLI's stdout/stderr, exit result, resulting state/history, process identity and data markers for each interleaving, including early exit vs readiness, duplicate starts, init/start/remove races, stop/remove overlap and interruption/retry. Synthetic product-binary runs remain test evidence and do not prove supported-Ubuntu, real PID-reuse, or permission-denial qualification.

테스트는 임시 디렉터리와 합성 데이터만 사용한다. systemd 서비스/타이머를 설치·검사·검증하거나 호스트 설정을 변경하지 않는다. 부팅, 로그아웃, 절전 복귀 및 목적별 예약은 이 테스트 범위 밖이며 후속 요구로 유지한다. 실제 Ubuntu 결과가 없으면 미검증으로 기록한다.

### 실행 후에도 유지할 기존 GAP

현재 traceability의 미해결 13개 `AC1.1.1`, `AC1.1.2`, `AC1.1.3`, `AC1.1.5`, `AC1.1.6`, `AC1.2.1`, `AC1.2.2`, `AC1.2.4`, `AC1.2.5`, `AC1.2.6`, `BR1.3`, `NFR5.4`, `NFR5.6`는 새 계획만으로 충족 처리하지 않는다. Step 14–15의 합성 시험은 통과했지만, 정식 고정 registry/release 전달, 지원 Ubuntu 적격성, 실제 권한/PID 재사용 적격성, 전체 제품 CLI 경합 매트릭스는 여전히 미검증이다. 각 인수 근거가 실제로 생길 때까지 관련 GAP을 열린 상태로 둔다. 기존 실행 근거와 test-support 결과는 `traceability.json`의 ID별 항목에 기록하며 환경 불확실성을 그대로 표시한다.

Review-05 validation summary에서 다섯 항목으로 축약 표기한 `AC1.2.4`, `AC1.2.5`, `BR1.3`, `NFR5.4`, `NFR5.6` 역시 미해결로 유지한다. 이 다섯 항목은 현재 traceability의 13개 GAP를 대체하지 않는다. 승인된 Step 15 테스트 경계는 합성 시험에서만 사용할 수 있다. NFR/보안 경계는 private root의 소유자·권한·canonical 검사, 고정 production 경로, 테스트 전용 barrier와 release compile guard로 보장한다. 합성 시험은 지원 Ubuntu 적격성 증거와 구분한다.
