# 기반 엔티티

```yaml
entities:
  - id: ENT-001
    name: InstallationIdentity
    description: 관측된 설치 파일 인스턴스의 식별 값
    attributes:
      - {name: identity, type: OpaqueText, required: true, unique: false, constraints: "장치, inode, 변경 시각 초·나노초로 구성"}
    constraints:
      - 관측값 누락은 식별 값의 부재로 유지한다.
    relationships: []
  - id: ENT-002
    name: MaintenanceRequest
    description: 확인 여부를 판정할 불변 요청 입력
    attributes:
      - {name: maintenanceRequestId, type: RequestId, required: true, unique: true}
      - {name: requestPurpose, type: Purpose, required: true, allowedForConfirmation: [UNINSTALL]}
      - {name: affectedObjectRefs, type: SetOfWorkRef, required: true}
    relationships:
      - {target: ENT-003, cardinality: "1 to 0..1", direction: outgoing}
  - id: ENT-003
    name: ConfirmedImpact
    description: 요청 식별자에 연결된 확인 입력
    attributes:
      - {name: maintenanceRequestId, type: RequestId, required: true, references: ENT-002}
      - {name: affectedObjectRefs, type: SetOfWorkRef, required: true}
    relationships: []
```

설치 파일 식별은 파일 관측의 동일성을 표현합니다. 요청과 확인 입력은 각각 원본 대상 참조 집합을 보유합니다. 확인 판정에는 비어 있지 않은 동일 원본 집합과 호출자가 제공한 모든 참조의 해석 성공이 각각 필요합니다.
