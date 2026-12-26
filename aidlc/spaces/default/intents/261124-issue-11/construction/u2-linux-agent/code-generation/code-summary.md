# U2 L01 구현 결과

> 이 문서의 기존 구현 및 R-01~R-04 단락은 이전 반복의 역사 기록이다. 그 안의 systemd 관측/중단 및 호스트 검증 진술은 현재 승인된 수동 백그라운드 설계의 구현/qualification 증거가 아니다. 현재 코드 상태와 검증 결과는 마지막 `현재 Code Generation 재진입 상태` 절을 기준으로 본다.

## 변경 파일과 경계

- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`은 워크스페이스와 Rust 1.93.1을 고정한다. runtime `libc` 0.2.192는 Linux target의 `SIGUSR1`, `flock`, effective UID 상수를 제공한다. C01 test-only dependencies serde 1.0.230, serde_json 1.0.157, sha2 0.10.9는 exact pin과 Cargo.lock에 기록한다. 승인 설계의 SQLite·HTTP·JCS·십진·시간대 후보는 후속 기능용이며 이번 바이너리에 들어가지 않았다. 이에 대한 호환과 고정은 미검증이다.
- `crates/u2-linux-agent`는 `OperationControl`과 `DataAccessPolicy`, `ActivityCollection`, `AnalysisPublication`, `PlanAdmission`, `PlanEvaluation`, `CalendarDelivery` 원 소유 경계를 유지한다. 실제 어댑터는 설치 파일·보존 경로·systemd에 한정한다. 나머지 여섯 소유 모듈에는 기존 책임과 후속 어댑터 경계를 표시했고 외부 호출·업무 효과를 구현하지 않았다.
- `scripts/verify-u2-l01.sh`는 Rust 검사 및 기존 U1 단위·보존 검사를 호출한다. `spec/u1`, `tests/u1` 등 기존 U1 제품 파일은 바뀌지 않았다.

## 사용 및 안전 경계

1. Rust 1.93.1로 `cargo build --locked --offline -p garmin-training-agent --release`를 실행한다. 관리자 권한이 있고 소유권을 확인한 비-root 일반 사용자 UID와 기본 GID가 있는 Ubuntu에서 생성된 바이너리를 `install <UID> <GID>`로 실행한다.
2. 선택한 일반 사용자로 `/usr/local/lib/garmin-training-agent/garmin-training-agent init` 및 `run`을 실행한다. `INITIALIZED`는 설치 초기화 상태다. 예약 등록 상태와 별도로 표시되며 설정 전체나 업무 실행이 준비됐다고 표시하지 않는다.
3. 설치된 바이너리를 관리자 권한으로 `remove` 실행하면 제거 영향과 확인 값이 나온다. 확인 뒤 `remove --confirm <값>`을 실행한다. 취소하려면 확인 명령을 실행하지 않는다. 상태가 달라지면 영향 범위를 다시 확인한다.

설치·제거와 일반 사용자 초기화는 같은 설치 디렉터리 잠금을 공유한다. 초기화는 설치 인스턴스와 보류된 제거 의도를 잠금 안에서 재확인한다. 제거는 L01 설치기가 소유 근거를 만들지 않는 systemd 등록에 대해 읽기 전용 확인을 수행한다. 고정 타이머나 연결 서비스의 부재를 입증하지 못하면 실행 파일을 포함한 제거를 보류한다. 예약 부재가 확인된 범위에서는 실행 파일의 장치·inode·변경 시각을 확인 값에 결합한다. 변경 전에 보호된 로컬 파일에 그 의도를 원자적으로 기록하며, 재시도에서 다른 설치 인스턴스를 거부한다. 기존 데이터와 등록 단위 파일은 보존한다. 실행 파일이 이미 사라진 중단 건을 마무리할 때는 원 설치 바이너리 사본이 필요할 수 있다.

## 검증과 범위

| 결과 | 증거 |
|---|---|
| Rust 도구 및 새 빌드 디렉터리 | Ubuntu 26.04 x86_64에서 Rust/Cargo 1.93.1 확인. 워크트리 내부 도구 사본의 fmt, Clippy `-D warnings`, 오프라인 릴리스 빌드, locked 테스트 통과. |
| 테스트 우선 | 제거 대역 Red 4 실패 후 5 통과. 지원 환경·권한·초기화 Red 5 실패 후 누적 11 통과. 한국어 CLI Red 4 실패와 관리 대상 판별 Red 2 실패 후 각각 Green 확인. 최종 Rust 단위/대역 15개, CLI 통합 4개 통과. |
| U1 회귀 | 기본 Python 환경은 18개 중 C01/C03 형식 확인 2개 실패했다. 기존 `tests/u1/requirements.txt`를 적용한 워크트리 내부 환경에서 18개 전부 및 `check_preserved_contracts.py`가 통과했다. |
| 실제 호스트의 제한 시험 | Ubuntu 26.04 systemd 259.9에서 읽기 전용 관리자 조회, 릴리스 도움말, 비관리자 설치·제거 권한 거부 및 미설치 실행 오류를 확인했다. |
| 미검증 | 격리된 지원 Ubuntu + systemd의 관리자 설치·일반 사용자 초기화 및 실행·실제 등록 중단·제거·재설치, 로그아웃/절전 및 OS 설정·권한 적격성. 주어진 실제 호스트의 설치 파일·등록을 변경하지 않았다. |

실행 가능한 단위 검증은 `scripts/verify-u2-l01.sh`를 Bash로 실행한다. 기존 U1 의존성을 설치한 Python은 `U1_PYTHON`으로 지정한다. 검증 명령의 정식 선택은 별도 승인 항목이다.

## 재진입 수정과 검증

이번 재진입의 제품 변경은 `src/main.rs`, `src/operation_control/installation.rs`, `src/operation_control/systemd.rs` 세 파일이다. 첫 구현의 18개 전달 대상과 스키마는 이전 증거에 기록되어 있다.

- R-01: 소유 근거가 없는 등록에 대한 합성 단위 회귀가 수정 전 실패(종료 101)했다. 수정 후 읽기 전용 관측과 모호한 등록의 변경 보류를 확인했다.
- R-02·R-03: 동일 내용의 교체 인스턴스 식별, 삭제 중단 뒤 의도 재열기 및 데이터 보존을 임시 작업트리 시험 데이터로 확인했다.
- R-04: 별도 테스트 프로세스가 동일 파일시스템 잠금을 얻지 못하고, 잠금 해제 뒤 다시 획득할 수 있음을 확인했다. 관리 CLI와 일반 사용자 CLI의 실제 호스트 경합은 미검증이다.
- 승인된 명령은 종료 0이다. Rust 22개(단위 18개, CLI 통합 4개), U1 18개, 포매터, Clippy, 오프라인 릴리스 빌드, U1 계약 보존을 통과했다. 호스트에서는 부재한 단위의 읽기 전용 systemd 속성만 대조했다.
- 관리자 설치·실제 등록된 타이머 중단·제거 및 재설치 종단, systemd 255 호스트 호환은 미검증이다. 기존 NOT-READY 리뷰 기록과 R-01~R-04는 독립 재검토에 인계한다.

## 현재 Code Generation 재진입 상태 (2026-12-25)

- `run`은 설치된 실행 파일을 내부 `__worker` 모드로 spawn한다. 부모는 spawn 직후 단조시계 30초 deadline을 잡고 attempt/install/nonce/PID에 결속된 readiness IPC와 동일 프로세스 생존을 확인한다. worker는 attempt 전용 stop socket을 준비한 뒤 readiness를 보낸다.
- 설치별 private data directory에 boot ID, PID/start time, executable device/inode, install ID, attempt ID, nonce, readiness receipt와 socket 경로를 0600 상태 파일로 원자 저장한다. 별도의 start-history는 spawn 전에 PENDING, readiness commit 뒤 STARTED로 기록한다. 알 수 없는 PENDING/손상 상태는 start/remove를 막는다.
- `stop`은 CLI 재시작 뒤 persisted tuple을 읽어 pidfd를 다시 얻고 동일 신원을 재검증한 다음 target-specific `SIGUSR1`을 해당 pidfd로 보낸다. worker-owned STOPPED receipt와 `/proc/<pid>` 부재 또는 zombie 상태를 확인한 뒤 상태 파일을 치운다. 정상 stop 이후 history와 receipt는 남아 재시도/remove 판정에 사용한다. 이 프로세스는 분리된 CLI의 kernel wait status를 얻지 못하므로 종료 확인은 worker receipt와 procfs 상태에 기반한다.
- 기본 remove는 history/state 부재가 확인된 never-started 설치 또는 STARTED history와 일치하는 정상 STOPPED receipt가 있는 경우에만 허용한다. PENDING, active identity, 불일치, 관측 실패는 보류한다. 설치 데이터 경로를 지우지 않는다. systemd availability/schedule 경로는 CLI에서 제거했고 systemd module은 export하지 않는다.
- 이전 반복의 미사용 `operation_control/systemd.rs` 파일도 삭제했다. 현재 source-manifest에는 수동 백그라운드 경로에 남은 소스만 열거한다.
- 합성 임시 디렉터리 integration tests는 실제 worker binary를 시작해 readiness/state 저장, CLI 재시작 뒤 pidfd 재획득과 신호, attempt-bound 정상 중지 receipt 및 제거 가능 상태를 확인한다. Fixture worker는 readiness 뒤 즉시 종료되는 경우와 30초 timeout 뒤 child가 종료·회수되는 경우를 검증한다. Controller 경합 tests는 동시 start, 동시 stop/remove 관측, 중단된 stop receipt 재시도를 확인한다. C01 단독 4개 test는 1.0.0 release fixture의 엄격한 field/version/digest 검사와 고정 C01 schema SHA-256을 확인한다. 이 결과는 test consumer 증거이며 product runtime C01 소비는 구현되지 않았다.

검증: `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh`는 마지막으로 실행한 전체 검증에서 종료 0이었다. 스크립트 내부 fmt, Clippy `-D warnings`, offline release build, Rust tests, U1 tests 및 contract preservation가 모두 통과했다. Rust 결과는 library 20개, C01 4개, CLI 11개다. 기본 Python은 `jsonschema[format]==4.19.2`가 없어 U1 tests 2개가 실패했고, 워크트리의 기존 `target/u1-verify` interpreter를 지정해 같은 전체 스크립트를 통과시켰다.

프로세스 lifecycle은 합성 테스트로 검증됐으며 실제 지원 Ubuntu 환경의 제품 install/init/start/stop/remove, release 재설치, PID 재사용, OS permission-denied 및 교차 아키텍처 실행은 수행하지 않았다. C01 test는 제품 runtime 소비를 증명하지 않는다. Controller-level 동시성 test는 실제 호스트에서 여러 CLI를 실행한 qualification을 증명하지 않는다. 제품 출력의 NFR11.5 evidence field는 없다. 합성 pass/fail 증거와 미검증 조건은 이 요약과 traceability에 구분해 기록했다. 미사용 systemd 소스는 삭제했고 systemd 조회·등록·qualification은 실행하지 않았다.

## 재진입 보완 (2026-12-25)

- Step 2/3 저장 전이 Red/Green: `history_replaces_an_interrupted_temp_without_losing_the_last_committed_value`는 부분 기록된 0600 임시 파일이 있을 때 이전 이력은 보존하면서 새 전이가 커밋되는지 확인한다. 수정 전 `ControllerError::Unknown`으로 실패했고, 소유자·일반 파일·0600을 검증해 stale 임시 파일만 치우도록 한 뒤 통과했다. 운영 상태와 이력은 잠금과 원자 rename 경계를 유지한다.
- 시작 통합 시험은 저장 상태의 install ID, attempt ID, readiness nonce와 receipt가 서로 결속된 10개 필드 형식임을 검사한다. 정상 중지 뒤 두 번째 stop은 `AlreadyStopped`로 관측되고 보존 자료가 그대로 남는다.
- Step 10은 합성 secret 및 `vaultref://` 표식이 CLI stdout/stderr에 나타나지 않는 검사를 추가했다. 테스트는 통과했으나 별도 설치 CLI 프로세스 간 경합, 권한 거부, 진단 채널의 운영 qualification이 없어 해당 계획 단계는 열린 상태다.
- NFR11.5/BR1.8용 `verification/u2-l01-evidence.json`은 실제 검사 호스트·권한·아키텍처·도구 버전·명령과 합성 성공, 실제 지원 Ubuntu 미적격, 미실행 조건 및 다음 확인을 분리한다. `tests/evidence_report.rs`가 이 분류와 필드를 확인한다. 이 보고서는 Ubuntu 제품 qualification을 주장하지 않는다.
- Step 6은 변경된 boot ID/start time/executable device·inode를 이용한 synthetic mismatch 검사까지 실행했다. 이 권한에서 procfs 접근 거부와 실제 PID 재사용을 강제할 수 없어 Step 6은 미완료다. 설치 바이너리로 수행하는 실제 lifecycle도 미실행이다.

이번 반복의 Red/Green 증거:

| 경계 | Red 증거 | Green 증거 |
|---|---|---|
| pidfd 중지 | socket 경로를 없앤 뒤 `Err(Unknown)` | `SIGUSR1`과 worker receipt로 해당 test 통과 |
| 동시 시작 | 두 번째 시작이 `Busy` 대신 `Unknown` 반환 | 설치별 `flock` 뒤 한 소유자와 한 `Busy` 확인 |
| 중지 receipt 재시도 | 완료 receipt가 있어도 `Err(Unknown)` | receipt 대조·상태 정리 뒤 재시도 통과 |
| readiness 뒤 조기 종료 | worker 종료 전 시작 성공이 반환됨 | persist 뒤 liveness 확인 추가 후 실패로 판정 |
| readiness timeout | 30.01초 후 미준비 child가 남음 | kill/wait 뒤 30.00초 test 통과, `/proc/<pid>` 부재 확인 |
| C01 | `--test c01_release`가 parser/digest helper 부재로 compile 실패 | helper와 fixture 추가 뒤 4개 test 통과 |

각 경계 test는 `cargo test --locked -p garmin-training-agent <filter> -- --exact`로 실행했다. 전체 검증 스크립트는 timeout test를 포함해 종료 0이었다.

The traceability GAPS remain limited to requirements without complete product or environment evidence; this run does not record lifecycle completion.

## 최신 승인 범위 수정 및 재검증 (2026-12-25)

- 승인 Step 7과 실제 중지 구현의 차이를 확인했다. 이전 코드는 pidfd를 열어 신원을 재검증했지만 종료 요청은 attempt-bound 소켓으로 보냈다. 현재 `stop`은 재검증한 pidfd에 `pidfd_send_signal(SIGUSR1)`을 보내며, worker의 attempt-bound STOPPED receipt와 `/proc/<pid>` 종료 상태 확인은 유지한다. `manual_worker_stop_uses_pidfd_when_stop_socket_path_is_unavailable` 통합 시험이 소켓 없이 pidfd 경로로 정상 종료되는 것을 확인한다.
- R-10: spawn 실패와 readiness 전 worker 조기 종료 뒤, child 부재를 확인한 경우 이력을 `FAILED|<install>|<attempt>`로 저장한다. `confirmed_failed_spawn_can_be_retried_without_manual_state_cleanup` 및 `exited_start_attempt_can_be_retried_without_manual_state_cleanup`는 수동 상태 삭제 없이 다음 시작과 중지가 가능한지 확인한다. 진짜 상태 불명인 PENDING은 계속 차단한다.
- R-11: readiness IPC 수신은 spawn 기준 deadline의 남은 시간으로 read timeout을 설정한다. `readiness_peer_that_keeps_stream_open_is_reaped_at_the_deadline`은 준비 문자열을 보낸 채 연결을 열어 둔 synthetic worker가 30.03초에 실패하고 종료·회수되며 FAILED 이력이 남는 것을 확인했다. 이 시험은 실제 OS 제품 설치 qualification을 뜻하지 않는다.
- R-08: 별도 로컬 C01 release fixture를 엄격 파싱하고 `createdAt`의 UTC `Z`, 유효 Gregorian 날짜/시각, digest 형식을 검사한다. manifest의 common, C03–C08 schema, 계약 fixture digest를 각각 현재 로컬 파일 바이트에서 계산해 비교한다. `cargo test --locked -p garmin-training-agent --test c01_release` 6개가 통과한다. C01/registry 원본은 변경하지 않았다.
- R-09 부분 보완: 독립 test process 두 개가 동일 설치의 start를 경합할 때 한 프로세스만 성공하고 다른 프로세스가 Busy를 받는다. 별도 test process의 stop과 remove observation 경합 뒤 재대조도 통과한다. 이 시험은 production `run`/`stop`/`remove` 명령의 호스트 설치 경로 경합 전체를 검증하지 않는다.
- 당시 기록에서 NFR5.6 미충족 사유는 runtime consumer 부재였다. 이후 `Approved C01/runtime and CLI fixture-root implementation` 절에 기록한 대로 제품 `run` 경로의 `ContractConsumer`와 합성 fixture 시험이 추가됐다. NFR5.6은 여전히 GAP이다. 이 checkout에는 authoritative release manifest/registry가 없고, 제공 환경에서의 artifact availability 및 실제 지원 Ubuntu qualification이 없다. 합성 C01 consumer 시험은 이 미검증을 해소하지 않는다.
- Step 6과 Step 10 체크는 미완료로 남긴다. 실제 PID 재사용·procfs/handle 권한 거부, product CLI 간 install/init/start/stop/remove 경합 및 interruption 복구를 모두 실행했다고 주장하지 않는다. traceability에서 AC1.2.4, AC1.2.5, BR1.3, NFR5.4 및 NFR5.6은 GAP으로 보존한다.

이번 수정에서 실행한 targeted evidence:

| 명령 | 결과 |
|---|---|
| `cargo test --locked -p garmin-training-agent --test cli confirmed_failed_spawn_can_be_retried_without_manual_state_cleanup` | PASS, 1 test |
| `cargo test --locked -p garmin-training-agent --test cli exited_start_attempt_can_be_retried_without_manual_state_cleanup` | PASS, 1 test |
| `cargo test --locked -p garmin-training-agent --test cli independent_controller_processes_serialize_start_and_stop_remove_races` | PASS, 별도 프로세스 경합 |
| `cargo test --locked -p garmin-training-agent --test cli readiness_peer_that_keeps_stream_open_is_reaped_at_the_deadline` | PASS, 30.03초 deadline 및 child 회수 |
| `cargo test --locked -p garmin-training-agent --test c01_release` | PASS, 6 tests |

전체 `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh`도 수정 후 종료 0이다: fmt, Clippy `-D warnings`, release build, library 22, C01 6, CLI 16, evidence-report 1, U1 18 tests 및 preserved-contract check가 통과했다. 실제 제품 설치 lifecycle와 지원 Ubuntu qualification은 수행하지 않았다.

독립 재검토는 아직 다시 실행하지 않았다. 이전 REVIEW-04 NOT-READY는 보존하며, 새 결과와 위 미해결 GAP을 함께 재검토 요청할 때까지 Code Generation 완료로 기록하지 않는다.

## 리뷰 후 정정 및 재검증 (2026-12-25)

- Reviewer 3가 보고한 `evidence_report`의 오래된 예상값을 현재 증거 보고서와 일치시켰다. 미실행 항목은 6개, Rust library 22개, C01 7개, CLI 16개다. `cargo test --locked -p garmin-training-agent` 전체가 종료 0으로 끝났다.
- C01 `createdAt` parser는 마지막 UTC `Z`를 요구하고, 허용된 fractional seconds를 검증하도록 고쳤다. fractional digits 없는 값, 비숫자 fraction, 비 UTC offset, 잘못된 달력·시각은 거부한다. 승인된 C01 schema/registry는 변경하지 않았다.
- `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh` 재실행에서 fmt, Clippy `-D warnings`, locked offline release build, 22 library, 7 C01, 16 CLI, 1 evidence-report, 18 U1 test가 통과했고 보존 계약 검사도 실행됐다. 준비 timeout과 열린 readiness stream deadline은 각각 전체 CLI suite에서 실행됐다.
- 세 번째 독립 Code Generation 리뷰의 NOT-READY와 이전 13 GAP 리뷰 기록은 변경하지 않았다. 현행 traceability는 38개 항목 각각에 구현/시험 대상과 evidence 설명을 보유하고, 미충족 범위를 축소해 보이지 않도록 현재 13개 GAP을 유지한다.
- 13 GAP: AC1.1.1, AC1.1.2, AC1.1.3, AC1.1.5, AC1.1.6, AC1.2.1, AC1.2.2, AC1.2.4, AC1.2.5, AC1.2.6, BR1.3, NFR5.4, NFR5.6. 각 ID의 실제 구현 파일, 통과한 합성 시험, 부족한 통합/환경 범위는 `traceability.json`의 해당 행에 별도로 기록한다.
- 남은 GAP 경계: 설치된 product CLI의 전체 install/init/run/stop/remove interleaving 및 모든 interruption/retry 조합, 실제 지원 Ubuntu qualification, 실제 PID reuse·procfs/pidfd permission-denied qualification, authoritative runtime C01 release artifact. `ContractConsumer` 제품 경로와 test-support fixture-root 경계는 구현·합성 시험 기록이 있지만, 이 증거는 위 전체 제품/환경 범위를 대체하지 않는다.
- Step 14/15의 test-support fixture-root 경계에 구현과 합성 제품 CLI 시험 기록이 있다. 이것은 실제 설치 환경 qualification이나 전체 CLI race matrix를 뜻하지 않는다. 현재 계획은 Step 14/15를 체크하고 해당 구현·시험 경로를 구체적으로 연결한다. R-15는 과거 독립 리뷰의 Major finding으로 보존되며, 이번 수정본은 새 Plan Approval 및 독립 재검토가 확인할 대상이다. 그 확인 전까지 R-15는 unresolved다.
- Step 6 및 Step 10은 체크하지 않았다. 공식 독립 재검토 요청은 기존 리뷰 완료/변경 수락 경계를 이유로 거부되어 새 결과가 없다. 그 결과를 숨기거나 NOT-READY를 변경하지 않고 13 GAP을 유지한다. 다음 코드 수정을 위해 승인 설계/계획 경계 변경이 필요한 항목은 구현하지 않았으며, 공식 승인 경로를 확인할 결정이 남아 있다.


## Approved C01/runtime and CLI fixture-root implementation (2026-12-25)

The Portfolio packet `197e2fe7` (approval `887e1660-daf1-4102-9960-72d317404ba9`) identified Steps 14 and 15 in the approved scope. The engine audit records the historical approval fingerprint `sha256:v3:e4ffd2733b02fc3a0afa509cc8edeaebb60a8b256738f5e4190a96b58443dbca` and planned source `c375a7d5686bb3b7c5cdd7e22cb0101946c5f8752620adf34db512f803f5d750`. The full approval-time plan text is not retained; the current plan had fingerprint `sha256:v3:c5df8b600c3162c4fbf6c2ef899ae2d31774836fb83bec297c3a56aa0e2c976d` and planned source `1969ff7754bb1899f48ab124a62ac795b9a873df295312e14fa7f422c04cf6a2` before this revision. The artifacts below preserve implementation evidence; this history does not imply the current revised plan has passed its new approval gate.

- `contract_consumer.rs` strictly parses the fixed local C01 release manifest, validates exact C01 and C03–C08 contract coverage, UTC timestamp and canonical digest syntax, then hashes exact bytes for the fixed registry artifacts. The `run` path invokes it after initialized/installation checks and before `ProcessController::start`, which is the first process-history write. The installed CLI test rejects a missing manifest with nonzero exit and confirms no start history exists. The checkout still lacks an authoritative release manifest; all currently successful consumer data is synthetic.
- `RuntimePaths` centralizes product filesystem paths. Default/release builds use fixed production paths and do not read `GTA_TEST_ROOT`. The opt-in `test-support` feature requires an existing canonical private 0700 root owned by the effective user; symlink roots are rejected. All injected install, data and registry paths are derived beneath that root. Test barriers and the early-exit worker mode are feature-only; `cargo check --release --features test-support` is rejected at compile time.
- Seven installed-product-CLI tests cover install/init/run/stop, missing C01 before attempt writes, early worker exit and retry, run/run contention, init/remove contention, interrupted stop/remove with successful retries, confirmed never-started removal, synthetic data preservation, and symlink root rejection. These are controlled Linux tests in a synthetic root, not supported-Ubuntu qualification.
- The traceability list still has 13 GAP rows. Updated evidence and residual conditions are recorded per row. Review-05's separate five highlighted GAP summary, prior NOT-READY reports, and the 5-versus-13 count discrepancy remain unchanged.
- Full verification script is `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh`; latest results are maintained in `verification/u2-l01-evidence.json`.

## R-15 plan and evidence alignment (2026-12-26)

- Build and Test artifact reuse packet `issue-11-build-test-artifact-reuse-20261226` is answered with human approval `ef59f8c1-e876-4223-8fcf-b98320da6e43`. The verbatim answer `[Answer]: 권장사항으로 진행해.` selected the presented Modify recommendation. Existing evidence is retained; the plan and test instructions now identify completed Step 14/15 implementation evidence and its limits.
- Step 14 links the runtime C01 consumer and actual `run` path to `contract_consumer.rs`, `tests/c01_release.rs`, `tests/cli.rs`, and the passing full verification. Step 15 links the test-only fixture-root implementation and product-binary interleaving tests to `paths.rs`, `tests/cli.rs`, and the same verification. Both are synthetic/local evidence. Step 16 remains unchecked, and the 13 traceability GAPs remain open.
- Historical Portfolio approval `197e2fe7` / `887e1660-daf1-4102-9960-72d317404ba9` and its recorded fingerprint/source remain preserved. The complete approval-time plan text is unavailable, and later plan revisions have different source identities. No historical approval is represented as approval of this current text. The current revision requires the engine's fresh Plan Approval and an independent review before it can be treated as accepted; R-15 remains unresolved until that review checks the updated artifact.
- Latest evidence remains `U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh` exit 0: fmt, Clippy `-D warnings`, locked offline release build, 22 library, 7 C01, 16 CLI, 1 evidence-report, 18 U1 tests, and preserved-contract check. Real supported-Ubuntu behavior, authoritative release manifest availability, real PID reuse and permission-denial behavior remain unverified.
