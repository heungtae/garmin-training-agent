# 통합 추적성 검사

엔진의 `sensor-traceability --stage build-and-test` 판정은 `pass: true`이며 미포함 항목은 없습니다. 별도 Unit DAG가 없는 단계 수준 검사입니다.

| ID | 소유 단계 | 검증 대상 | 상태 |
|---|---|---|---|
| FR1 | code-generation | `Cargo.toml` | 포함 |
| FR2 | code-generation | `crates/u2-linux-agent/src/installation_identity.rs` | 포함 |
| FR3 | code-generation | `crates/u2-linux-agent/src/confirmed_removal_request.rs` | 포함 |
| NFR1 | code-generation | [코드 요약](../code-generation/code-summary.md) | 포함 |
