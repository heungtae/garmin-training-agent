# U2 L01 엔티티

이 모델은 [12개 AC](../../../inception/user-stories/stories.md), [승인된 FR/NFR](../../../inception/requirements-analysis/requirements.md), [OperationControl 소유 경계](../../../inception/domain-design/components.md), [U2 L01 범위](../../../inception/units-generation/unit-of-work.md)에 따라 설치, 수동 프로세스 수명주기, 기본 제거 및 보존 검증에 필요한 데이터만 나타낸다. 목적별 예약·systemd·후속 U2 교환 흐름은 포함하지 않는다.

```yaml
entities:
  - name: InstallationInstance
    owner: OperationControl
    description: 이 설치본의 경로, 초기화 상태, 시작 이력 및 유효 자료 보존 기준
    identifier: installationId
    attributes:
      - { name: installationId, type: Id, required: true, unique: true }
      - { name: installationRoot, type: PathRef, required: true, unique: true }
      - { name: lifecycleState, type: Enum, required: true, allowed_values: [UNINSTALLED, INSTALLED, INITIALIZED, REMOVING, REMOVED, UNKNOWN] }
      - { name: initializationRevision, type: Revision, required: false }
      - { name: startHistoryState, type: Enum, required: true, allowed_values: [NEVER_STARTED, STARTED, UNKNOWN] }
      - { name: lastObservedAt, type: Timestamp, required: false }
      - { name: preservedDataRefs, type: Set<DataRef>, required: true, default: [] }
    constraints:
      - installationId remains stable across start/stop/remove retries for the same installation.
      - UNKNOWN history or observation is never treated as NEVER_STARTED or ABSENT.
      - Runtime secret values are not attributes and must not appear in output/logs.
    relationships:
      - { target: StartAttempt, cardinality: one-to-many, direction: InstallationInstance to StartAttempt }
      - { target: ProcessObservation, cardinality: one-to-many, direction: InstallationInstance to ProcessObservation }
      - { target: MaintenanceRequest, cardinality: one-to-many, direction: InstallationInstance to MaintenanceRequest }
      - { target: DataPreservationCheck, cardinality: one-to-many, direction: InstallationInstance to DataPreservationCheck }

  - name: StartAttempt
    owner: OperationControl
    description: One user-requested start with fresh identity-bound readiness and process observations
    identifier: attemptId
    attributes:
      - { name: attemptId, type: Id, required: true, unique: true }
      - { name: installationId, type: Id, required: true, references: InstallationInstance.installationId }
      - { name: requestNonce, type: Nonce, required: true, unique: true }
      - { name: startedAt, type: Timestamp, required: true }
      - { name: readinessDeadline, type: Timestamp, required: true }
      - { name: readinessState, type: Enum, required: true, allowed_values: [PENDING, READY, EXITED_BEFORE_READY, TIMED_OUT, FOREIGN_SIGNAL, UNKNOWN] }
      - { name: processRef, type: ProcessRef, required: false }
      - { name: attemptState, type: Enum, required: true, allowed_values: [STARTING, RUNNING, FAILED, UNKNOWN] }
      - { name: failureReason, type: SafeDiagnostic, required: false }
    constraints:
      - Readiness is valid only for this attemptId, requestNonce, installationId and processRef.
      - READY is not success if the same process is observed stopped before success is returned.
    relationships: []

  - name: ProcessObservation
    owner: OperationControl
    description: Time-bound evidence of whether a process belongs to this installation and its observed state
    identifier: observationId
    attributes:
      - { name: observationId, type: Id, required: true, unique: true }
      - { name: installationId, type: Id, required: true, references: InstallationInstance.installationId }
      - { name: attemptId, type: Id, required: false, references: StartAttempt.attemptId }
      - { name: processRef, type: ProcessRef, required: false }
      - { name: ownershipState, type: Enum, required: true, allowed_values: [OWNED, NOT_OWNED, UNKNOWN] }
      - { name: runState, type: Enum, required: true, allowed_values: [RUNNING, ABSENT, EXITED, UNKNOWN] }
      - { name: observedAt, type: Timestamp, required: true }
      - { name: normalExitVerified, type: Boolean, required: false }
      - { name: diagnostic, type: SafeDiagnostic, required: false }
    constraints:
      - A process name alone cannot establish ownership.
      - Observations are snapshots and must be refreshed after a race, target change or interrupted operation.
    relationships: []

  - name: MaintenanceRequest
    owner: OperationControl
    description: Confirmed stop or default-removal scope; data deletion is a distinct explicit purpose
    identifier: requestId
    attributes:
      - { name: requestId, type: Id, required: true, unique: true }
      - { name: installationId, type: Id, required: true, references: InstallationInstance.installationId }
      - { name: purpose, type: Enum, required: true, allowed_values: [STOP, DEFAULT_REMOVE, DELETE_DATA] }
      - { name: scopeSnapshot, type: Set<ObjectRef>, required: true }
      - { name: confirmedScope, type: Set<ObjectRef>, required: false }
      - { name: requestedAt, type: Timestamp, required: true }
      - { name: requestState, type: Enum, required: true, allowed_values: [PREVIEWED, CONFIRMED, IN_PROGRESS, COMPLETED, CANCELLED, BLOCKED, UNKNOWN] }
      - { name: blockReason, type: SafeDiagnostic, required: false }
      - { name: preservedDataRefs, type: Set<DataRef>, required: true, default: [] }
    constraints:
      - Confirmation must match the previewed scope exactly.
      - DEFAULT_REMOVE preserves data and unrelated OS registrations; DELETE_DATA requires its own scope confirmation.
      - Unknown process/history state leaves the request BLOCKED without modifying the process, installation files or data.
    relationships: []

  - name: DataPreservationCheck
    owner: OperationControl
    description: Synthetic before/after comparison of protected valid data references without storing their values
    identifier: checkId
    attributes:
      - { name: checkId, type: Id, required: true, unique: true }
      - { name: installationId, type: Id, required: true, references: InstallationInstance.installationId }
      - { name: operationRef, type: Id, required: true }
      - { name: dataRef, type: DataRef, required: true }
      - { name: beforeFingerprint, type: Digest, required: true }
      - { name: afterFingerprint, type: Digest, required: false }
      - { name: result, type: Enum, required: true, allowed_values: [MATCH, CHANGED, MISSING, NOT_CHECKED, UNKNOWN] }
    constraints:
      - Test evidence uses synthetic data and fingerprints only; no real health/identity/credential data.
      - NOT_CHECKED and UNKNOWN are not preservation success.
    relationships: []
```

`InstallationInstance` owns stable install and history identity. Each start has a fresh `StartAttempt`; process ownership and liveness come from `ProcessObservation`. `MaintenanceRequest` freezes the operation scope, while `DataPreservationCheck` records synthetic integrity evidence without the protected contents.
