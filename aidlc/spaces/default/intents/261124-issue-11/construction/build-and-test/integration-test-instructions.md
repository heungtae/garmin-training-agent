# 통합 시험

[단위 명령](../u2-linux-agent/code-generation/unit-test-instructions.md)의 Rust CLI 테스트 16개와 U1 회귀 18개를 실행했다. 해당 Rust test binary에는 실제 worker-process start/readiness/stop, pidfd signal, failed-start retry, 동시 controller-process start 및 controller-process stop/remove observation tests가 있다. 이들은 제품의 고정 경로 `run`/`stop`/`remove` CLI interleavings를 대신하지 않는다. 실제 supported-Ubuntu lifecycle와 privilege/PID reuse qualification은 미실행이며, systemd 등록/검증은 승인 범위 밖이다. 현재 검증 결과와 13 GAP별 근거는 [검증 결과](test-results.md)와 [교차 단위 추적](cross-unit-traceability.md)에 기록한다.
