# 등록 입력의 논리 모델

```yaml
entities:
  - name: RuntimeConfiguration
    description: "#14의 확정 설정 개정 참조"
    attributes:
      - {name: configurationId, type: Id, required: true, unique: true}
      - {name: configurationRevision, type: Id, required: true, unique: false, constraints: "동일 구성의 유효 확정 개정"}
    relationships: []
  - name: ScheduleRegistration
    description: "#15가 목적별 등록을 대조할 때 사용하는 기존 등록 개념"
    attributes:
      - {name: scheduleId, type: Id, required: true, unique: true}
      - {name: configurationId, type: Id, required: true, unique: false, references: RuntimeConfiguration}
      - {name: configurationRevision, type: Id, required: true, unique: false, constraints: "실제 적용된 확정 개정과 일치"}
      - {name: jobPurpose, type: Enum, required: true, unique: false, allowed_values: [COLLECTION_SYNC, PLAN_CHECK]}
    relationships:
      - {field: configurationId, target: RuntimeConfiguration, direction: source_to_target, source_cardinality: "0..*", target_cardinality: "1", kind: many_to_one}
```

한 설정에는 여러 목적별 등록이 연결될 수 있다. 보호된 영속 등록 의도와 설치 인스턴스는 #15가 같은 시도에 결속할 때 사용하는 로컬 증거다. 저장 필드와 인터페이스는 통합 조정에서 확인한다.
