# R-05 교차 추적 결과

## Upstream Inputs

This result covers `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/code-generation-plan.md`, `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/unit-test-instructions.md`, and `aidlc/spaces/default/intents/261215-r05-input-integration/construction/code-generation/code-summary.md`.

`bun .codex/tools/aidlc.ts engine sensor-traceability --stage build-and-test` returned `pass: true` and `uncovered: []`.

This refactor scope has no Unit DAG; each row is owned by stage-level Code Generation. The sensor reports the following implementation target for each requirement:

| ID | Coverage | Owning Stage / Unit | Target File | Verification |
|---|---|---|---|---|
| FR1 | Covered | code-generation / no Unit | `crates/u2-linux-agent/src/registration_inputs.rs` | `Met`; Rust tests passed |
| FR2 | Covered | code-generation / no Unit | `crates/u2-linux-agent/src/registration_inputs.rs` | `Met`; Rust tests passed |
| FR3 | Covered | code-generation / no Unit | `crates/u2-linux-agent/src/registration_inputs.rs` | `Met`; Rust tests passed |
| FR4 | Covered | code-generation / no Unit | `crates/u2-linux-agent/src/registration_inputs.rs` | `Met`; Rust tests passed |
| FR5 | Covered | code-generation / no Unit | `crates/u2-linux-agent/src/registration_inputs.rs` | `Met` for synthetic scope; #15 remains deferred/unverified |
| NFR1 | Covered | code-generation / no Unit | `crates/u2-linux-agent/src/registration_inputs.rs` | `Met`; preserved-contract tests and baseline diff passed |
| NFR2 | Covered | code-generation / no Unit | `crates/u2-linux-agent/src/registration_inputs.rs` | `Met`; synthetic fixtures and tests only |

No uncovered IDs were reported. This traceability result does not establish operational-provider integration, real concurrency, systemd publication, Ubuntu host qualification or issue-11 resumption.
