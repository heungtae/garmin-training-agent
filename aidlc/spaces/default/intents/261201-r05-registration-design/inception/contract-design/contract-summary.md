# R-05 등록 근거 계약 설계

## 경계와 소유권

| # | Provider Unit | Consumer | Mechanism | Owner |
|---|---|---|---|---|
| R-05 | U2 #15 등록 경로 | U2 #11 제거 경로 | OperationControl 내부의 보호된 등록 근거와 검증 판정 | U2 OperationControl |
| 입력 #12 | 보호된 저장 경계 | U2 #15 및 #11 | 영속 등록 의도 기록의 보호 및 조회 | #12 저장 경계 |
| 입력 #14 | 확정 설정 경계 | U2 #15 및 #11 | 확정 구성과 개정 조회 | U2 OperationControl |
| 호스트 입력 | Ubuntu systemd | U2 #15 및 #11 | 실제 timer 및 대응 oneshot의 내용·상태 관측 | systemd 상태는 관리자 환경이 제공 |

## 내부 계약의 논리 명세

다음 명세는 발행자와 소비자가 대조할 의미를 설명한다. 실제 저장 표현, 공개 스키마, 식별자 형식 및 호스트 명령은 이 문서에서 확정하지 않는다.

```yaml
owner: OperationControl
publisher: "#15 registration"
consumer: "#11 removal"
identities:
  configuration: configurationId
  schedule: scheduleId
  maintenanceRequest: maintenanceRequestId
registrationEvidence:
  binds:
    - installationIdentity
    - scheduleId
    - schedulePurpose
    - configurationId
    - configurationRevision
    - protectedRegistrationIntent
    - actualTimerAndOneshotPair
    - effectiveUnitContentAndObservedRegistrationState
removalAssessment:
  scope: explicitlyConfirmedSelection
  perRegistration: [ownershipDetermination, reason]
  overall: [outcome, reason]
  mutationPrecondition: allSelectedRegistrationsHaveCurrentOwnershipEvidence
```

- `configurationId`는 기존 구성 참조다. `configurationRevision`은 같은 구성의 어느 확정 개정이 등록에 적용됐는지 대조하는 값이다. `scheduleId` 및 `maintenanceRequestId`는 각각 기존 예약과 제거 요청을 식별한다.
- #15는 영속 의도와 확정 개정에 기초해 실제 timer·oneshot 쌍을 관측한다. 단위와 대응 관계, 실제 적용 내용 및 상태를 검증할 수 있을 때만 완전한 근거로 발행한다. 중단·부분 완료·관측 실패는 소유 근거 발행 성공으로 처리하지 않는다.
- #11은 사용자 확인 범위를 기준으로 보호된 근거를 읽고 실제 관측을 다시 대조한다. 다른 설치, 누락·변경된 단위, 개정 불일치, 누락·손상된 영속 의도나 관측 불가를 구별한다. 단위 이름이나 과거 성공 기록만으로 소유를 인정하지 않는다.
- 선택 두 건 중 하나라도 미확인이면 각 건의 판정과 전체 보류 사유를 보고하고 두 건 모두 변경하지 않는다. 선택 밖 예약은 변경 범위에서 제외한다. 근거를 읽는 중 오류, 시간 초과 또는 검증 후 변경이 드러나면 변경 전에 선택 전체를 보류한다. 재시도는 현재 범위와 근거를 새로 검증한 뒤 수행한다.
- 전체 소유 확인은 변경을 시도하기 위한 조건이다. 실제 신규 시작 중단 확인 이후에만 그 결과를 보고한다. 진행 중 작업, 미확인 효과 및 기존 데이터는 보존한다. 변경 시작 이후 일부 오류가 발생하는 경우 실제로 관측된 결과와 미확인 범위를 보고하는 규칙은 기능 설계에서 명세한다.
- 운영자에게 예약별 판정과 전체 사유를 한국어로 표시한다. 근거와 결과에는 인증정보, 개인정보 및 실제 활동·건강 자료를 포함하지 않는다.

## 호환성과 결정 경계

기존 Common/C01~C08의 스키마와 결과 값은 현재 변경 범위에서 제외된다. C08의 업무 결과는 로컬 예약 소유 근거로 사용하지 않는다. 구현에서 다른 단위 또는 외부 소비자가 사용하는 공용 표현이 필요하면 해당 생산자·소비자, 필드·버전·오류 호환성을 명시해 감독자에게 별도 계약 승인으로 올린다. 필수 근거의 의미나 버전을 검증할 수 없는 기존 로컬 등록은 변경 없이 보류한다.

| 경계 | 후속 설계 및 검증 항목 | 차단 범위 |
|---|---|---|
| #12 입력 | 기록 보호, 재조회, 발행 중단과 재시도 규칙 | 실제 등록 근거 발행 |
| #14 입력 | 확정 개정 관측 및 변경 중 일관성 판정 | 실제 등록과 제거 검증 |
| systemd | 적용 단위와 내용의 관측 범위, 검증과 변경 사이 경합, 중단 후 실제 결과 검증 | Ubuntu 관리자 검증 및 #11 재개 |
| #15 → #11 | 실제 발행 근거 및 독립 검토 증거 | #11 차단 유지 |

## Sources

- [작업 단위](../units-generation/unit-of-work.md) 및 [작업 단위 의존성](../units-generation/unit-of-work-dependency.md)
- [구성 요소](../domain-design/components.md), [A 결정](../domain-design/domain-design-questions.md) 및 [요구사항](../requirements-analysis/requirements.md)
- [기존 U2 엔티티 설계](../../../261115-garmin-design/construction/u2-linux-agent/functional-design/entities.md) 및 [기존 공유 계약](../../../261115-garmin-design/inception/contract-design/contract-summary.md)
