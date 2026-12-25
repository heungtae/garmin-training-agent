# R-05 도메인 구성 요소

```yaml
components:
  - name: OperationControl
    summary: 설치별 예약 등록과 확인된 범위의 제거를 관리한다.
    behaviour: >
      확정 설정과 보호된 등록 의도에 실제 timer와 oneshot 관측을 연결한다.
      선택 범위 전체의 소유가 확인될 때만 신규 예약 시작을 중단한다.
      하나라도 소유 확인에 실패하면 전체를 무변경 보류하고 예약별 판정과 전체 사유를 표시한다.
    responsibilities:
      - "#15 등록 경로에서 소유 근거를 발행한다."
      - "#11 제거 경로에서 선택 범위를 확인하고 신규 시작 중단 여부를 판단한다."
    depends_on: []
    dependents: []
    external_dependencies:
      - {name: "#12 보호된 영속 저장", kind: other, purpose: 등록 의도의 보호 및 재조회}
      - {name: systemd, kind: other, purpose: 실제 timer와 oneshot 관측 및 신규 시작 제어}
    entities:
      - name: RuntimeConfiguration
        identifier: configurationRevision
        attributes: [configurationRevision, installationIdentity, confirmedScheduleSettings]
      - name: ScheduleRegistration
        identifier: registrationId
        attributes: [registrationId, installationIdentity, purpose, configurationRevision, intentRef, unitObservation, ownershipEvidence]
      - name: MaintenanceRequest
        identifier: requestId
        attributes: [requestId, confirmedSelection, registrationDeterminations, overallOutcome, overallReason]
```

## Component Diagram

```mermaid
flowchart LR
    OC["OperationControl"]
```

OperationControl이 등록과 제거를 담당한다. #14의 확정 설정 개정은 기존 OperationControl의 RuntimeConfiguration에서 읽는다. #12는 보호된 의도 입력을, systemd는 실제 등록 관측을 제공한다.

## Component Summary

| Component | Purpose | Depends On | Dependents | Entities Owned |
|---|---|---|---|---|
| OperationControl | 등록 소유 근거 발행 및 제거 사전 판정 | 없음 | 없음 | RuntimeConfiguration, ScheduleRegistration, MaintenanceRequest |

## Entity Ownership

| Entity | Owning Component | Identifier | Attributes | References |
|---|---|---|---|---|
| RuntimeConfiguration | OperationControl | configurationRevision | installationIdentity, confirmedScheduleSettings | 확정 개정 입력 #14 |
| ScheduleRegistration | OperationControl | registrationId | installationIdentity, purpose, configurationRevision, intentRef, unitObservation, ownershipEvidence | RuntimeConfiguration, #12 의도, systemd 관측 |
| MaintenanceRequest | OperationControl | requestId | confirmedSelection, registrationDeterminations, overallOutcome, overallReason | 선택한 ScheduleRegistration |

## External Dependencies

| Component | Dependency | Kind | Purpose |
|---|---|---|---|
| OperationControl | #12 보호된 영속 저장 | other | 등록 의도 조회 및 보호 |
| OperationControl | systemd | other | 실제 두 단위의 내용과 상태 관측 및 신규 시작 제어 |

## Rationale

| Component | 경계 근거 |
|---|---|
| OperationControl | 승인된 U2 설계에서 설정·예약·유지보수의 소유자다. 발행과 제거를 같은 정책 경계에 두면 같은 설치, 개정, 의도와 등록을 기준으로 판단할 수 있다. |

예약별 소유 판정과 요청 전체 결과를 구분한다. 단일 예약을 선택하면 다른 예약은 변경 범위에서 제외한다. 두 예약을 선택하면 두 건을 모두 평가하고 하나라도 미확인일 때 두 건 모두 변경하지 않는다. 두 판정과 전체 보류 사유를 함께 표시한다. 소유가 확인된 항목도 전체 보류 시 중단 완료로 표시하지 않는다. 선택 전체가 일치하고 변경 전 검증이 유효한 경우에만 신규 시작 중단을 시도한다. 이미 시작된 작업과 데이터는 보존한다. 실제 중단이 관측된 뒤에 성공을 표시한다. 전원 장애나 외부 변경 이후의 상태 확인과 재시도는 후속 설계 항목이며, 변경 작업 자체의 원자성을 여기서 가정하지 않는다.

FR4의 설계 산출물 및 통합 순서 제안의 추적 대상은 OperationControl이다. 런타임 기능의 합격 판정으로 해석하지 않는다.

## Sources

- [승인된 요구사항](../requirements-analysis/requirements.md) FR1~FR4, NFR1~NFR2
- [승인된 R-01 응답](domain-design-questions.md) Q1
