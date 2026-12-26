# U2 L01 업무 규칙

규칙은 FR1.1, NFR1, NFR5, NFR11 및 US1.1/US1.2의 12개 AC를 다룬다. 규칙은 이번 #11 수동 실행·중지·기본 제거 범위에 한정한다.

```yaml
rules:
  - id: BR1.1
    statement: 지원 환경과 권한을 확인하고 준비 실패를 성공으로 표시하지 않는다.
    category: validation
    applies_to: [InstallationInstance, StartAttempt]
    trigger: build, install, initialize or start request
    logic: IF OS, required dependencies, paths and permissions satisfy the supported profile THEN proceed; ELSE stop before success, preserve existing valid state, and report the observed cause and corrective action in Korean.
    violation: Do not report installed, initialized or started success; retain the previous valid state.
    source: [FR1.1, NFR11, AC1.1.1, AC1.1.2]

  - id: BR1.2
    statement: Start succeeds only on fresh readiness and live-process evidence for the current request.
    category: constraint
    applies_to: [StartAttempt, ProcessObservation]
    trigger: manual start request
    logic: IF readiness is bound to this installation, attempt, nonce and process AND the process is observed running before success is returned THEN mark RUNNING; ELSE mark failure or unknown. Exit before readiness is failure even with exit code zero. A stale, foreign or unobserved signal never qualifies.
    violation: Do not return success; report readiness/process observation and a safe retry or inspection action.
    source: [FR1.1, AC1.1.1, AC1.1.5]

  - id: BR1.3
    statement: Start and initialization are serialized per installation and every race is reconciled against current state.
    category: constraint
    applies_to: [InstallationInstance, StartAttempt, ProcessObservation]
    trigger: duplicate, concurrent or retried initialize/start/stop/remove request
    logic: IF another operation holds the installation transition THEN do not create a second process or repeat an uncertain side effect; re-read installation and process state before retry. Stop only a verified owned process.
    violation: Keep the request incomplete or blocked and report current known state; never stop a similarly named or unrelated process.
    source: [NFR5, AC1.1.6, AC1.2.5]

  - id: BR1.4
    statement: Configuration and protected valid data are preserved on failed write, restart, interruption and default removal.
    category: policy
    applies_to: [InstallationInstance, DataPreservationCheck]
    trigger: initialize, save, abnormal exit, manual restart, removal or retry
    logic: IF a candidate write fails or an operation is interrupted THEN do not replace the last valid state or claim completion. Compare synthetic protected data before/after; redact synthetic secret markers from output, logs and generated evidence.
    violation: Preserve the valid prior state; record only safe observations and mark unchecked comparison unknown.
    source: [NFR1, NFR5, AC1.1.3, AC1.2.2, AC1.2.4]

  - id: BR1.5
    statement: Stop targets only the verified process owned by this installation and requires normal exit plus absence confirmation.
    category: authorization
    applies_to: [ProcessObservation, MaintenanceRequest]
    trigger: stop or stop-and-remove request
    logic: IF the previewed target remains the same and ownership is verified THEN request normal termination and re-observe; mark stopped only when normal exit and no running process for this installation are confirmed. If it is already confirmed stopped, repeated stop reports that state.
    violation: Unknown ownership, target change, permission refusal, timeout, abnormal exit or remaining process blocks success and default removal; preserve unrelated processes and OS registrations.
    source: [AC1.2.1, AC1.2.3, AC1.2.5]

  - id: BR1.6
    statement: Default removal requires exact user-confirmed scope and verified absence of this installation's running process.
    category: authorization
    applies_to: [InstallationInstance, ProcessObservation, MaintenanceRequest]
    trigger: default removal request
    logic: IF the installation has never started and both that history and current process absence are confirmed THEN remove only the confirmed installation scope. IF it previously ran, require confirmed normal stop and current absence. IF history, ownership or current state is unknown, block without changing process, installation files or data.
    violation: Report the unknown condition and recheck action; do not downgrade UNKNOWN to NEVER_STARTED or ABSENT.
    source: [AC1.2.1, AC1.2.3, AC1.2.5, AC1.2.6]

  - id: BR1.7
    statement: Data deletion is a distinct operation from default removal.
    category: authorization
    applies_to: [MaintenanceRequest, DataPreservationCheck]
    trigger: explicit delete-data request
    logic: IF purpose is DELETE_DATA THEN show its exact impact scope and require separate confirmation before any data owner changes data. DEFAULT_REMOVE never deletes preserved data.
    violation: Preserve data and report that deletion was not performed when confirmation is absent, mismatched or ownership is unclear.
    source: [FR1.1, AC1.2.2, AC1.2.6]

  - id: BR1.8
    statement: Verification claims distinguish synthetic, actual-environment and unverified conditions.
    category: policy
    applies_to: [InstallationInstance, DataPreservationCheck]
    trigger: build, dependency qualification, installation or test report
    logic: IF a dependency candidate lacks compatibility evidence THEN do not claim it qualified. State target OS and run conditions, separate synthetic checks from observed Ubuntu checks, and mark unmet environment conditions unverified.
    violation: No unsupported compatibility or end-to-end claim; retain the missing condition and next evidence needed.
    source: [NFR11, AC1.1.4, AC1.2.4]
```

| Rule | L01 use |
|---|---|
| BR1.1 | Environment, dependency, permission and install/init failure |
| BR1.2 | Current-attempt readiness and immediate-start failure |
| BR1.3 | Per-installation serialization and race/retry reconciliation |
| BR1.4 | Existing configuration/data and safe diagnostics |
| BR1.5 | Verified owned-process stop and normal-exit confirmation |
| BR1.6 | Confirmed default removal; never-started vs unknown-state handling |
| BR1.7 | Separate explicit data deletion |
| BR1.8 | Compatibility and environment evidence classification |
