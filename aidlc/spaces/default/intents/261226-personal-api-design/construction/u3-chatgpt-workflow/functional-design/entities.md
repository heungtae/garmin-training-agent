# U3 워크플로 엔티티 — Personal API 개정

근거: [unit-of-work](../../../inception/units-generation/unit-of-work.md), [requirements](../../../inception/requirements-analysis/requirements.md), [components](../../../inception/domain-design/components.md), [contract-summary](../../../inception/contract-design/contract-summary.md). 기존 `261115-garmin-design`의 [U3 엔티티 모델](../../../../261115-garmin-design/construction/u3-chatgpt-workflow/functional-design/entities.md)이 여섯 원 소유 엔티티의 전체 속성·기준이며, 이 문서는 이번 개정에 필요한 논리 뷰다. 기존 계약의 필수 필드·권한·엔티티 소유권을 바꾸지 않는다. `FR`/`NFR`은 명시된 intent별로 식별한다.

## Entity Model

```yaml
model:
  unit: u3-chatgpt-workflow
  owner: CoachingWorkflow
  baseline: "261115-garmin-design/construction/u3-chatgpt-workflow/functional-design/entities.md"
  revision: "261226-personal-api-design"
  attribute_defaults: {required: true, unique: false, default: none, min: none, max: none}
  entities:
    - name: TrainingGoal
      description: 정확한 사용자 목표와 목표 개정
      attributes:
        - {name: goalId, type: opaque_id, required: true, unique: true}
        - {name: goalRevision, type: opaque_id, required: true}
        - {name: sport, type: enum, required: true, allowed_values: [running]}
        - {name: confirmation, type: enum, required: true, allowed_values: [INCOMPLETE, NEEDS_CONFIRMATION, CONFIRMED]}
      constraints: ["개정의 목표 확인과 계획 게시 승인을 혼동하지 않음"]
      relationships:
        - {to: AuthoredPlanVersion, cardinality: "1 -> 0..*", direction: "계획에서 목표 개정 참조"}
    - name: AuthoredPlanVersion
      description: 정확한 목표·정책·근거를 결합한 불변 계획 버전
      attributes:
        - {name: versionId, type: opaque_id, required: true, unique: true}
        - {name: goalId, type: opaque_id, required: true, references: TrainingGoal.goalId}
        - {name: policyDigest, type: digest, required: true, references: "external C04"}
        - {name: analysisReferences, type: artifact_reference_array, required: true, default: []}
        - {name: state, type: enum, required: true, allowed_values: [PROPOSAL], default: PROPOSAL}
      constraints: ["계획 내용 변경은 새 버전과 새 승인 의사 필요", "수영 기록은 가능 시간·기존 운동 맥락으로만 사용; 수영 전용 계획 추가 없음"]
      relationships:
        - {to: AuthoredSession, cardinality: "1 -> 1..*", direction: "계획이 세션을 포함"}
        - {to: ApprovalDeclaration, cardinality: "1 -> 0..*", direction: "승인 선언이 정확한 계획 내용을 참조"}
        - {to: PlanTransferReceipt, cardinality: "1 -> 0..*", direction: "전달 관측이 정확한 버전을 참조"}
    - name: AuthoredSession
      description: 완전한 러닝 계획의 버전별 세션
      attributes:
        - {name: sessionVersionId, type: opaque_id, required: true, unique: true}
        - {name: versionId, type: opaque_id, required: true, references: AuthoredPlanVersion.versionId}
        - {name: sport, type: enum, required: true, allowed_values: [running]}
        - {name: expectedDuration, type: positive_quantity_seconds, required: true, min: exclusive_zero}
      constraints: ["기간·사용자 가능 시간·고정 운동·휴식 충돌을 확인", "실제 완료 운동을 변경하지 않음"]
      relationships: []
    - name: ApprovalDeclaration
      description: 사용자 의사 선언이며 독립 검증된 승인 증명이 아님
      attributes:
        - {name: approvalId, type: opaque_id, required: true, unique: true}
        - {name: targetDigest, type: digest, required: true}
        - {name: action, type: enum, required: true, allowed_values: [PUBLISH_PLAN, REPLACE_PLAN, WITHDRAW_PLAN, CANCEL_PUBLICATION]}
        - {name: evidenceLocator, type: nullable_reference, required: true, default: null}
      constraints: ["사용자의 명시적 의사·정확한 내용·행위를 결합", "근거 프로필 미확인이면 선언만 보존하고 검증 완료 주장 금지"]
      relationships: []
    - name: PlanTransferReceipt
      description: 저장 의도별 실제 확인·부분 실패 관측
      attributes:
        - {name: receiptId, type: opaque_id, required: true, unique: true}
        - {name: workId, type: opaque_id, required: true}
        - {name: result, type: enum, required: true, allowed_values: [PENDING, SUCCESS, PARTIAL, FAILED, OUTCOME_UNKNOWN, CONFLICT, BLOCKED], default: PENDING}
        - {name: verifiedReference, type: nullable_artifact_reference, required: true, default: null}
      constraints: ["재읽기와 버전·내용 확인 전 SUCCESS 금지", "STORE와 RECEIVE·VALIDATE·EVALUATE·CALENDAR 구분"]
      relationships: []
    - name: AuthoredPlanInstruction
      description: 정확한 계획 버전과 미래 세션 영향의 처분 요청
      attributes:
        - {name: requestId, type: opaque_id, required: true, unique: true}
        - {name: expectedVersionId, type: opaque_id, required: true, references: AuthoredPlanVersion.versionId}
        - {name: action, type: enum, required: true, allowed_values: [REPLACE, WITHDRAW, CANCEL_PUBLICATION]}
        - {name: impactScope, type: enum, required: true, allowed_values: [ALL_FUTURE, SELECTED_FUTURE]}
      constraints: ["미래 영향과 정확한 사용자 승인 의사 확인", "완료 운동·다른 계획 보호"]
      relationships:
        - {to: ApprovalDeclaration, cardinality: "1 -> 0..*", direction: "처분 선언이 정확한 요청 digest 참조"}
```

분석 스냅샷·원 공유 정책·승인 검증·실제 운동·Calendar 결과는 U3 원 소유 엔티티가 아니다. U3는 U1 계약으로 정확한 버전의 자료와 허용 상태를 읽고 참조한다. 미확인 정보는 새 wire 필드나 값으로 임의 생성하지 않는다.
