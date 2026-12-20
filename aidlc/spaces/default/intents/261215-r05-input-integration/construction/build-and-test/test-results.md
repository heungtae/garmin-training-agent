# R-05 검증 결과

## Upstream Inputs

Commands and targets come from `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/code-generation-plan.md`, `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/unit-test-instructions.md`, and `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/code-summary.md`.

## Build Status

`cargo build --locked -p garmin-training-agent` — exit 0. Cargo reported the dev profile finished successfully.

## Test Results

| 명령 | 결과 |
|---|---|
| `cargo test --locked -p garmin-training-agent --lib` | exit 0; 22 passed, 0 failed, 0 ignored |
| `cargo test --locked -p garmin-training-agent --test registration_inputs` | exit 0; 1 passed, 0 failed, 0 ignored |
| `python3 -B -m unittest discover -s tests/r05 -p 'test_registration_inputs.py' -v` | exit 0; 3 passed |
| `uv run --no-project --with-requirements tests/u1_exchange/requirements.txt python3 -B -m unittest discover -s tests/u1_exchange -p 'test_*.py' -v` | exit 0; 43 passed |
| `uv run --no-project --with-requirements tests/u1/requirements.txt python3 -B -m unittest discover -s tests/u1 -p 'test_*.py' -v` | exit 0; 18 passed |
| `uv run --no-project --with-requirements tests/u1/requirements.txt python3 -B -m unittest discover -s tests/u1 -p 'check_preserved_contracts.py' -v` | exit 0; 5 passed |

**Total:** 92 tests passed, 0 failed, 0 skipped. No coverage floor is defined by the active `minimal` Testing Contract, so no coverage report was required.

## Other Checks

- `cargo fmt --check -p garmin-training-agent` — exit 0.
- `cargo clippy --locked -p garmin-training-agent --all-targets -- -D warnings` — exit 0.
- `git diff --exit-code f1be543 -- spec/u1 src/u1_exchange tests/u1 tests/u1_exchange` — exit 0; no changes in those baseline paths.
- `bun .codex/tools/aidlc.ts engine sensor-traceability --stage build-and-test` — `pass: true`, `uncovered: []`, FR1–FR5 and NFR1–NFR2 covered by `crates/u2-linux-agent/src/registration_inputs.rs`.
- `required-sections` and `upstream-coverage` — both passed for `build-instructions.md`, `build-and-test-summary.md`, `test-results.md` and `cross-unit-traceability.md`.
- `type-check` — not applicable: no changed or generated TypeScript/TSX file matches the sensor.

## Target Verification Matrix

| Target ID | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|
| FR1 | Matching installation passes; missing/unreadable/mismatched installation holds | Rust library suite 22 passed; integration test 1 passed | build-and-test | Met |
| FR2 | Protected intent and binding fields are checked independently; missing, unreadable, unknown protection and mismatches hold | Rust library suite 22 passed, including 19 individually replayed input-boundary rows | build-and-test | Met |
| FR3 | Revision evidence is independent and must be committed, readable and match target/configuration | Rust library suite 22 passed | build-and-test | Met |
| FR4 | Changed/restored observations, stale sources and changed/missing retry inputs hold; retries reread sources | Rust library suite 22 passed | build-and-test | Met |
| FR5 | Synthetic fixture expectations map to Rust actuals for in-scope rows; #15-only cases remain outside product-verification claims | `code-summary.md`; Rust 22 passed; R-05 Python 3 passed | build-and-test | Met |
| NFR1 | Protected U1 paths are unchanged; preserved-contract tests pass | preserved-contract suite 5 passed; baseline diff exit 0 | build-and-test | Met |
| NFR2 | Inputs and evidence use synthetic fixture values | R-05 Python 3 passed; Rust library 22 passed; synthetic fixture inspection | build-and-test | Met |

No build or test command failed. No browser, production provider, real concurrent store, systemd or host test was run; these are outside the synthetic R-05 verification and remain unverified.
