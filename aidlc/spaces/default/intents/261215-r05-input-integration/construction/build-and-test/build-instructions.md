# R-05 빌드 지침

## Upstream Inputs

Build and Test consumes `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/code-generation-plan.md`, `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/unit-test-instructions.md`, and `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/code-summary.md`. Commands and synthetic-only limits follow these approved Code Generation outputs.

## Prerequisites and Environment

- 승인된 `fe461ab` 기반의 Rust 1.93.1 toolchain, Cargo, rustfmt, Clippy를 사용한다. 기존 `Cargo.lock`이 있으므로 Cargo 명령은 `--locked`로 실행한다.
- Python 3와 uv는 기존 R-05 및 U1 회귀 테스트에 사용한다. 추가 패키지 설치, 환경 변수, Garmin 자격 증명, 서비스나 호스트 설정은 필요하지 않다.
- 모든 테스트 입력은 `tests/r05`의 합성 fixture다. 실제 데이터나 서비스에 연결하지 않는다.

## Build and Verification Commands

작업 트리 루트에서 다음 명령을 실행한다.

```bash
cargo build --locked -p garmin-training-agent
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

The Cargo commands compile the Rust package and run both library-level boundary tests and the unavailable operational-boundary integration test. The final diff command confirms the listed legacy U1 paths remain unchanged from the registered baseline. No application deployment or systemd action belongs to this stage.

## Troubleshooting

- If Cargo cannot obtain a locked dependency, record the exact command and error; do not update `Cargo.lock` or add dependencies without a separate approved change.
- If a Python test cannot import its declared dependencies, use only the `uv run --with-requirements` command above and record the failure if it persists.
- A green synthetic test does not qualify the production provider, real concurrent observation, systemd publication, or host behavior.
