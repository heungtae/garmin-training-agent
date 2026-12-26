## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-02T02:31:06Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Major | aidlc/spaces/default/intents/261201-r05-registration-design/construction/u2-linux-agent/functional-design/functional-spec.md > 등록 근거 발행 3단계 | S05는 발행 직전 개정 변경 시 근거가 확정되지 않는다고 하지만 발행 흐름은 관측 시점과 확정 시점 사이에 #14 개정, #12 의도 또는 실제 등록이 변경됐을 때 확정을 막는 조건을 명시하지 않는다. 최초 관측만 모아 완성된 기록을 쓰면 이미 무효인 근거를 새로 발행할 수 있다. | 관측한 동일 등록 시도의 설치·개정·의도·실제 단위 쌍이 확정 시점에도 유효하다는 것을 발행 전제에 넣는다. 유효 여부를 보장할 수 없거나 중단된 시도라면 완결 근거가 보이지 않도록 보류하고 S05를 해당 조건에 연결한다. | Resolved (reviewer) |
| R-02 | Major | aidlc/spaces/default/intents/261201-r05-registration-design/construction/u2-linux-agent/functional-design/functional-spec.md > 제거 전 검증 및 결과 5~6단계 및 S06 | 신규 시작 중단의 사후 검증에 필요한 관측과 경계가 빠져 있다. 예를 들어 timer 정지와 함께 기존 실행이 보였더라도 대기 중인 예약 기동이 이후 시작될 수 있는 상태라면 FR3 합격 여부를 결정할 수 없다. | 보호할 기존 실행과 차단할 새 시작의 경계를 정하고, 잔여 예약 기동이 없음을 입증할 관측을 기능 수준에서 명시한다. 관측이 불충분하면 미확인으로 두고 기존 작업 보존과 예약 신규 시작 차단을 별도 증거 항목으로 확인한다. | Resolved (reviewer) |

> R-01 Reviewer note: 발행 3단계와 BR1.1에서 동일 시도의 설치·확정 개정·보호 의도·실제 단위 쌍 및 상태가 확정 시점까지 일치해야 완료 근거를 공개하도록 했다. S05는 각 입력 변경과 관측 단절을 주입해 완료 근거가 보이지 않는지 확인한다.

> R-02 Reviewer note: 제거 5~6단계, BR3.1, S06이 중단 경계 전 실행과 대기 기동을 구별한다. 새 기동 차단 및 대기 기동의 제거·실행 전 차단을 확인하고 기존 실행의 보존은 별도 증거로 확인한다. 관측이 부족하면 성공 대신 미확인으로 기록한다.

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| sensor-traceability | PASS | FR1~FR4의 대상이 유효하고 결손·고아가 없다. |
| YAML 및 상대 링크 검사 | PASS | 엔티티 3개, 규칙 4개와 기능 설계의 상대 링크 9개를 확인했다. |

### Summary

두 의견에 대한 변경을 설계에서 확인했다. 실제 #15 발행 및 Ubuntu 관리자 환경 검증은 남아 있으며, 해당 증거 확보 전까지 #11은 차단 상태다.
