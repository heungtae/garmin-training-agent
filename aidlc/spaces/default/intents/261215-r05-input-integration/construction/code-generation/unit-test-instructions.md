# R-05 입력 통합 테스트 지침

## Test Setup

승인된 `fe461ab`의 Cargo 작업 공간과 Rust 1.93.1, rustfmt, Clippy를 사용한다. Rust 표준 테스트 프레임워크와 `Cargo.lock`을 사용한다. `tests/r05`의 원본 합성 모델은 Python 표준 라이브러리에서 실행한다. U1 회귀는 저장소가 정한 요구 파일을 uv 임시 환경에 적용한다.

기존 Python 회귀 명령은 제품 변경 전 기준선과 변경 후에 동일하게 실행한다. 승인된 Testing Contract의 test-after 순서에 따라 U2 판정 구현 이후 새 Rust 합성 테스트를 작성하고 실행한다.

## Commands

지정된 작업 트리 루트에서 실행한다. 첫 Rust 명령은 최소 기반 반영 직후와 통합 변경 뒤에 실행한다. 입력 통합 테스트 명령은 대상 테스트 파일을 작성한 뒤 실행한다.

```bash
cargo test --locked -p garmin-training-agent --lib
cargo test --locked -p garmin-training-agent --test registration_inputs
cargo fmt --check -p garmin-training-agent
cargo clippy --locked -p garmin-training-agent --all-targets -- -D warnings
python3 -B -m unittest discover -s tests/r05 -p 'test_registration_inputs.py' -v
uv run --no-project --with-requirements tests/u1_exchange/requirements.txt python3 -B -m unittest discover -s tests/u1_exchange -p 'test_*.py' -v
uv run --no-project --with-requirements tests/u1/requirements.txt python3 -B -m unittest discover -s tests/u1 -p 'test_*.py' -v
uv run --no-project --with-requirements tests/u1/requirements.txt python3 -B -m unittest discover -s tests/u1 -p 'check_preserved_contracts.py' -v
git diff --exit-code f1be543 -- spec/u1 src/u1_exchange tests/u1 tests/u1_exchange
```

## Expected Coverage

| 항목 | 검증 대상 |
|---|---|
| FR1 | 설치 일치, 누락, 불일치 및 관측 불가 |
| FR2 | 두 작업 목적, 등록 의도 보호와 결속 필드별 대조, 값 일치 상태에서 보호 근거 부재 또는 잘못된 출처·범위·대상 |
| FR3 | 개정 누락, 미확정, 다른 구성·개정 및 관측 불가, 값 일치 상태에서 확정 근거 부재 또는 잘못된 출처·범위·대상 |
| FR4 | 안정된 관측, 범위 시작 실패 및 조회 0회, 세 입력별 시도 중 변경, 원복, 일관성 미입증, 새 범위의 재관측, 출처별 이전 관측 반환 보류 |
| FR5, NFR1~NFR2 | 원본 합성 사례의 기대와 입력 경계 범위 Rust 실제 판정을 사례별 연결, #15 후속 사례의 명시적 보류, 기존 U2·U1 계약 회귀 및 합성 값만 사용 |

현재 Testing Contract에는 수치화된 라인 커버리지 기준이 없다. 요구사항별 인수 조건의 실행 증거를 검토한다.

## Test Doubles and Data

개정 출처와 의도 출처의 구성·개정 값을 독립적으로 변경하여 각각의 불일치를 검증한다. 정상 일치 후 각 출처의 변경 또는 누락으로 재시도하고 새 관측과 보류 판정을 확인한다. R-02 회귀는 `registration-input-cases.json`의 원본 `changes`를 각 출처의 관측에 하나씩만 적용하는 Rust 테스트 케이스로 재현한다. 특히 `wrong intent installation`은 `ObservedIntent.installation`만 다르게 하고 `ObservedInstallation`을 기준값으로 유지해야 하며, 다른 소스의 값도 함께 바뀌는 케이스는 이 원본 사례의 증거로 인정하지 않는다. 각 적용 가능한 원본 행마다 ID·사례명·단일 변경·기대·Rust 실제·테스트 식별자를 결과 표에 기록한다.

의도 누락/읽기 불가/보호 불명, 설치·구성·개정·예약 ID·목적별 불일치, 확정 개정 누락/미확정/구성·개정 불일치/읽기 불가, 설치 관측 누락·불일치·읽기 불가 및 재시도 시 이전 관측은 각각 원본 값에 근거해 독립적으로 실행한다. 하나의 파라미터화 Rust 테스트가 여러 행을 실행해도 각 row의 상태 설정과 관측 판정은 분리되어야 한다.

원본 `V04` unit manager/target/body/override/registered/active 관측, `V05` 관측 종료 시점 설치·개정·의도·unit 재검증 및 consistency proof, `V06` interrupted attempt와 unit의 stale retry, `V09` timer/oneshot 실제 등록 상태는 #15의 timer/oneshot 및 발행 책임에 해당하는 행만 후속으로 표시한다. 해당 행의 Python 모델 결과는 기록할 수 있지만 Rust의 실행 결과나 제품 판정으로 표시하지 않는다. `V07`은 합성 결과와 운영 연결 미검증 사실을 보고하는 검증 행이지 운영 통합의 증거가 아니다.

내부 읽기 경계를 합성 저장소와 변경이 제어되는 제공자로 대체한다. 실제 입력 판정 경로는 유지한다. 범위 발급, 각 출처의 읽기 횟수, 승인된 보호·확정 근거, 관측 중 변경, 최종 일관성 결과를 제어한다. 이전 관측은 값이 같아도 원래 범위와 함께 반환하고 새 범위로 바꿔 붙이지 않는다. 정상 재시도는 각 읽기가 다시 수행됐는지와 반환 근거의 새 범위 결속을 함께 검증한다.

합성 설치 식별자와 구성·예약 값을 사용한다. 원본 V01~V09의 Python 발행 모델 검증 결과를 실제 #15 동작이나 Ubuntu 관리자 V-01~V-05 실행으로 산입하지 않는다.
