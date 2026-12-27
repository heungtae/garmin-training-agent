# U2 Linux 에이전트 — 기능 개정 데이터 모델

상위 근거: [unit-of-work](../../../inception/units-generation/unit-of-work.md), [requirements](../../../inception/requirements-analysis/requirements.md), [components](../../../inception/domain-design/components.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [단위 요구사항 배정](../../../inception/units-generation/unit-of-work-story-map.md). 이 문서는 기존 intent `261115-garmin-design`의 [U2 전체 논리 모델](../../../../261115-garmin-design/construction/u2-linux-agent/functional-design/entities.md)을 보존하고 개인 API 영향을 덧붙인다. 아래 교환 표현은 기존 각 엔티티의 소유권을 이전하지 않는다. 원문 FR/NFR 번호는 해당 intent를 함께 식별한다.

## Entity Model

```yaml
model_version: personal-api-revision-2026-12
scope: u2-linux-agent
entities:
  - name: SourceQuery
    description: 개인 원천에 대한 단일 실행의 로컬 검색 범위
    owner: ActivityCollection
    attributes:
      - {name: runId, type: opaque_string, required: true, unique: true}
      - {name: localPeriod, type: half_open_period_with_timezone, required: true}
      - {name: sports, type: set, required: true, allowed_values: [running, swimming]}
      - {name: queryDates, type: inclusive_local_date_range, required: true}
      - {name: offset, type: nonnegative_integer, required: true}
    constraints: [원천 검색의 현지 시작일 양끝 포함을 내부 반열림 구간으로 재검사, offset은 영속 완료 커서가 아님]
    relationships:
      - {to: CollectionRun, cardinality: '1 -> 1', direction: 'query -> run'}
  - name: CollectionRun
    description: 조회의 관측과 중단 결과를 유지하는 실행
    owner: ActivityCollection
    attributes:
      - {name: runId, type: opaque_string, required: true, unique: true}
      - {name: state, type: enum, required: true, allowed_values: [PENDING, RUNNING, PARTIAL, ERROR, FINISHED]}
      - {name: observedEnd, type: boolean, required: true}
      - {name: sourceCompleteness, type: enum, required: true, allowed_values: [UNVERIFIED, PARTIAL, VERIFIED]}
      - {name: missingPeriods, type: period_list, required: true}
      - {name: failureCode, type: error_code_or_null, required: true}
    constraints: [빈 페이지는 관측일 뿐 원천 완전성 증거가 아님, sourceRevision 적격성 확인 실패는 ERROR와 실행 종료]
    relationships:
      - {to: ActivityObservation, cardinality: '1 -> 0..*', direction: 'run -> observations'}
      - {to: PublicationAttempt, cardinality: '1 -> 0..*', direction: 'run -> attempts'}
  - name: ActivityObservation
    description: 원천 활동의 식별 가능한 로컬 관측
    owner: ActivityCollection
    attributes:
      - {name: activityId, type: opaque_string, required: true, unique: true}
      - {name: sport, type: enum, required: true, allowed_values: [running, swimming, unknown]}
      - {name: startedAt, type: offset_timestamp_or_unverified, required: true}
      - {name: sourceRevision, type: opaque_string_or_unverified, required: true}
      - {name: detailStatus, type: enum, required: true, allowed_values: [AVAILABLE, FAILED, NOT_REQUESTED]}
      - {name: metricStates, type: field_state_map, required: true}
    constraints: [목록과 상세 ID 비교, 정수 ID 정밀도 보존, 후보 lastUpdateDate 자체로 revision 적격성을 가정하지 않음]
    relationships:
      - {to: MetricObservation, cardinality: '1 -> 0..*', direction: 'activity -> metrics'}
  - name: MetricObservation
    description: 원천 필드와 값의 상태 및 목적별 단위
    owner: ActivityCollection
    attributes:
      - {name: field, type: source_field_name, required: true}
      - {name: state, type: enum, required: true, allowed_values: [observed, computed, estimated, missing, not_collected, not_applicable, withheld]}
      - {name: quantity, type: nonnegative_decimal_with_unit_or_null, required: true}
      - {name: sourceRef, type: opaque_string_or_null, required: true}
    constraints: [미허용은 withheld, 관측 0과 null을 구분, 지원하지 않는 pool unit은 missing]
    relationships: []
  - name: PublicationAttempt
    description: 승인된 투영의 대상별 게시 의도와 확인 결과
    owner: AnalysisPublication
    attributes:
      - {name: attemptId, type: opaque_string, required: true, unique: true}
      - {name: destination, type: enum, required: true, allowed_values: [LOCAL, DRIVE, GITHUB]}
      - {name: policyVersion, type: opaque_string, required: true}
      - {name: state, type: enum, required: true, allowed_values: [PENDING, CONFIRMED, FAILED, UNKNOWN, CONFLICT]}
    constraints: [대상별 독립 상태, 결과 미확인에서 무조건 재생성 금지, 기존 유효본 보존]
    relationships:
      - {to: PolicyGrant, cardinality: 'many -> 1', direction: 'attempt -> grant'}
  - name: PolicyGrant
    description: 특정 대상과 목적의 현재 동의 및 필드 범위
    owner: DataAccessPolicy
    attributes:
      - {name: grantId, type: opaque_string, required: true, unique: true}
      - {name: destination, type: destination_alias, required: true}
      - {name: purpose, type: purpose, required: true}
      - {name: allowedFields, type: field_path_set, required: true}
      - {name: current, type: boolean, required: true}
    constraints: [검증 불가 또는 철회 시 신규 전송 금지, 민감 필드 기본 제외]
    relationships: []
```

기존 OperationControl·DataAccessPolicy·ActivityCollection·AnalysisPublication·PlanAdmission·PlanEvaluation·CalendarDelivery의 단일 소유와 기존 데이터·계획·승인·게시 엔티티는 기준 모델을 따른다. 위 모델은 표현의 논리 경계이며 물리 DB나 실제 서버 응답을 뜻하지 않는다.
