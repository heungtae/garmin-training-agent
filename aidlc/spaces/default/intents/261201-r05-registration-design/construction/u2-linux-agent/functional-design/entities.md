# R-05 엔티티

```yaml
entities:
  - name: RuntimeConfiguration
    owner: OperationControl
    description: "#14가 확정한 유효 구성의 R-05 참조"
    identifier: configurationId
    attributes:
      - {name: configurationId, type: Id, required: true, unique: true, constraints: 구성 수명 동안 불변}
      - {name: configurationRevision, type: Id, required: true, unique: false, constraints: 동일 구성의 확정 개정 대조}
    relationships: []
  - name: ScheduleRegistration
    owner: OperationControl
    description: 목적별 등록과 로컬 소유 근거
    identifier: scheduleId
    attributes:
      - {name: scheduleId, type: Id, required: true, unique: true}
      - {name: configurationId, type: Id, required: true, unique: false, references: RuntimeConfiguration}
      - {name: configurationRevision, type: Id, required: true, unique: false, constraints: 실제 적용한 확정 개정}
      - {name: jobPurpose, type: Enum, required: true, unique: false, allowed_values: [COLLECTION_SYNC, PLAN_CHECK]}
      - {name: ownershipEvidence, type: LocalEvidence, required: false, unique: false, constraints: 설치 식별·보호된 의도·실제 적용 단위 쌍 및 상태를 연결}
    constraints: [구성과 목적별 활성 등록 최대 한 건, 소유 근거 누락 시 변경 보류]
    relationships:
      - {field: configurationId, target: RuntimeConfiguration, direction: source_to_target, source_cardinality: "0..*", target_cardinality: "1", kind: many_to_one}
  - name: MaintenanceRequest
    owner: OperationControl
    description: 확인 범위를 가진 기존 유지보수 요청
    identifier: maintenanceRequestId
    attributes:
      - {name: maintenanceRequestId, type: Id, required: true, unique: true}
      - {name: requestPurpose, type: Enum, required: true, unique: false, constraints: 이 흐름은 UNINSTALL만 허용}
      - {name: affectedObjectRefs, type: "Set<WorkRef>", required: true, unique: false, constraints: 확인 대상의 정확한 참조 집합}
      - {name: confirmedImpact, type: Impact, required: true, nullable: true, unique: false, constraints: 동일 범위 확인 필요}
      - {name: ownerOutcomes, type: "List<WorkRef>", required: true, unique: false, constraints: 기존 소유자별 결과 참조}
    constraints: [범위 확대 시 기존 확인 재사용 금지]
    relationships: []
```

기존 엔티티 세 종류의 R-05 관련 속성을 표시했다. 제거 요청의 대상 참조에서 승인된 예약을 해석한다. 결과의 예약별 판정과 전체 사유는 같은 요청 식별자에 연결한다. 보호된 등록 의도는 #12 입력 참조로 읽는다. 공유 데이터 형식이나 위치는 별도 승인 사항이다.
