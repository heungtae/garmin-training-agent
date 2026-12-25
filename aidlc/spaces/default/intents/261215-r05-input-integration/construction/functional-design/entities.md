# R-05 입력 통합 엔티티

## Entity Definitions

```yaml
entities:
  - name: RegistrationTarget
    description: 해당 시도에서 고정하는 비교 대상
    attributes:
      - {name: installationIdentity, type: InstallationIdentity, required: true}
      - {name: configurationId, type: Identifier, required: true}
      - {name: configurationRevision, type: Revision, required: true}
      - {name: scheduleId, type: Identifier, required: true}
      - {name: jobPurpose, type: Purpose, required: true, allowed: [COLLECTION_SYNC, PLAN_CHECK]}
    constraints:
      - 식별자는 기존 의미와 동등성 규칙을 따르고 대상 값은 시도 중 고정한다.
  - name: ObservedInstallation
    description: 실제 설치에서 현재 시도에 읽은 식별 관측값
    attributes:
      - {name: identity, type: InstallationIdentity, required: true}
      - {name: scope, type: AttemptLocalHandle, required: true}
    constraints:
      - fe461ab의 설치 식별 값과 비교 동작을 사용한다. 설치를 읽은 경계가 현재 범위를 결속한다.
  - name: ObservedRevision
    description: 대상 구성에서 별도로 읽은 현재 설정 개정
    attributes:
      - {name: configurationId, type: Identifier, required: true}
      - {name: revision, type: Revision, required: true}
      - {name: scope, type: AttemptLocalHandle, required: true}
      - {name: commitmentEvidence, type: CommittedRevisionEvidence, required: true}
    constraints:
      - 대상 설정의 확정 상태를 관할하는 조회 경로만 현재 유효 확정 근거를 발급한다. 근거는 출처, 범위, 구성 ID, 개정에 결속된다.
  - name: ObservedIntent
    description: 보호된 영속 의도와 그 결속 정보
    attributes:
      - {name: binding, type: RegistrationTarget, required: true}
      - {name: scope, type: AttemptLocalHandle, required: true}
      - {name: protectionEvidence, type: ProtectedIntentEvidence, required: true}
    constraints:
      - 보호된 영속 저장소를 관할하는 읽기 경로만 보호 근거를 발급한다. 근거는 출처, 범위, 읽은 의도의 전체 결속에 연결된다.
  - name: InputAttempt
    description: 관측 범위를 성공적으로 확보한 시도 및 그 범위에서 한 번 산출한 판정
    attributes:
      - {name: observationScope, type: AttemptLocalHandle, required: true}
      - {name: target, type: RegistrationTarget, required: true}
      - {name: outcome, type: InputDecision, required: false, allowed: [Match, Hold]}
    constraints:
      - 관측 결과나 일관성 증거를 다른 시도로 옮길 수 없다.
      - 정상 값 이외의 입력 관측 결과는 누락과 관측 불가를 구분한다.
      - 범위 확보에 실패하면 엔티티가 생기기 전에 호출 결과로 Hold를 반환한다.
relationships:
  - {from: RegistrationTarget, to: InputAttempt, cardinality: "1 to 0..*"}
  - {from: InputAttempt, to: ObservedInstallation, cardinality: "1 to 0..1"}
  - {from: InputAttempt, to: ObservedRevision, cardinality: "1 to 0..1"}
  - {from: InputAttempt, to: ObservedIntent, cardinality: "1 to 0..1"}
```

## Summary

대상은 여러 시도에서 재사용할 수 있다. 정상 관측값은 각 시도에만 속한다. `Match`와 `Hold`는 내부 입력 판정을 나타낸다. 기존 예약 등록 상태는 별도 계약으로 유지한다. [승인된 요구사항](../../inception/requirements-analysis/requirements.md)
