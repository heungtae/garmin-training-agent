# L01 엔티티

[승인 엔티티 원문](../../../../261115-garmin-design/construction/u2-linux-agent/functional-design/entities.md)의 OperationControl 소유 엔티티를 적용한다. 나머지 6개 소유자와 엔티티의 경계는 원문을 따른다.

```yaml
{
  "unit": "u2-linux-agent",
  "entities": [
    {
      "name": "RuntimeConfiguration",
      "owner": "OperationControl",
      "description": "검증된 유효 운영 설정",
      "identifier": "configurationId",
      "attributes": [
        {
          "name": "configurationId",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": "해당 엔티티 전체",
          "references": null,
          "constraints": "원 소유 컴포넌트가 발급하며 수명 동안 불변"
        },
        {
          "name": "timezone",
          "type": "Timezone",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "실제 IANA 식별자"
        },
        {
          "name": "collectionScope",
          "type": "Set<Id>",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "허용 종목/지표만; 비지원은 수집 설정 활성화 불가"
        },
        {
          "name": "initialCollectionPeriod",
          "type": "Period",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "startInclusive < endExclusive"
        },
        {
          "name": "collectionInterval",
          "type": "Duration",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "양수; 기본 PT1H; NFR 실행 프로필 지원 범위"
        },
        {
          "name": "planCheckInterval",
          "type": "Duration",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "양수; 기본 PT15M; 독립 변경"
        },
        {
          "name": "connectionIds",
          "type": "Set<Id>",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": "ServiceConnection",
          "constraints": "등록 연결 목록이며 목적별 활성 선택/전송 동의를 뜻하지 않음; 삭제 연쇄 없음"
        },
        {
          "name": "analysisTargets",
          "type": "Set<AnalysisTargetSelection>",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "목적=ANALYSIS의 명시적 활성 선택. 빈 집합은 로컬 보존·분석 외부 미게시. 저장소별 유일, 미등록/역할 불일치/독자 누락은 설정 거절"
        },
        {
          "name": "planInboxConnectionId",
          "type": "Id",
          "required": true,
          "nullable": true,
          "unique": false,
          "references": "ServiceConnection",
          "constraints": "계획 수신 전용 drive DIRECT_SERVICE 선택. null이면 PLAN_CHECK 수신 보류; analysisTargets 변경으로 자동 해제/선택하지 않음"
        },
        {
          "name": "calendarDefaults",
          "type": "TimingPolicy",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "승인 C05 및 현재 C04와 동일; 기본 시각 미설정 시 게시 보류"
        },
        {
          "name": "configurationRevision",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "검증된 변경마다 새 개정; 동시 갱신은 기대 개정 대조"
        },
        {
          "name": "installationState",
          "type": "Enum",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "설치 상태는 예약/외부 성공을 의미하지 않음",
          "allowed_values": [
            "INITIALIZED",
            "READY",
            "REMOVING",
            "REMOVED"
          ]
        }
      ],
      "constraints": [
        "한 사용자/한 PC의 활성 설정은 하나",
        "무효 후보는 유효본을 대체하지 않음"
      ],
      "relationships": [
        {
          "field": "connectionIds",
          "target": "ServiceConnection",
          "direction": "source_to_target",
          "source_cardinality": "0..*",
          "target_cardinality": "0..*",
          "kind": "many_to_many"
        },
        {
          "field": "analysisTargets",
          "target": "ServiceConnection",
          "direction": "source_to_target",
          "source_cardinality": "0..*",
          "target_cardinality": "0..*",
          "kind": "many_to_many"
        },
        {
          "field": "planInboxConnectionId",
          "target": "ServiceConnection",
          "direction": "source_to_target",
          "source_cardinality": "0..*",
          "target_cardinality": "0..1",
          "kind": "many_to_one"
        }
      ]
    },
    {
      "name": "ScheduleRegistration",
      "owner": "OperationControl",
      "description": "목적별 예약 등록과 독립 중단/재개",
      "identifier": "scheduleId",
      "attributes": [
        {
          "name": "scheduleId",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": "해당 엔티티 전체",
          "references": null,
          "constraints": "원 소유 컴포넌트가 발급하며 수명 동안 불변"
        },
        {
          "name": "configurationId",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": "RuntimeConfiguration",
          "constraints": "삭제 연쇄 없음; 정확한 식별자만 참조"
        },
        {
          "name": "jobPurpose",
          "type": "Enum",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "허용값 이외 거절",
          "allowed_values": [
            "COLLECTION_SYNC",
            "PLAN_CHECK"
          ]
        },
        {
          "name": "registeredAt",
          "type": "Timestamp",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "UTC Z; 원천 활동 시각은 OffsetTimestamp 사용"
        },
        {
          "name": "lastTriggeredAt",
          "type": "Timestamp",
          "required": true,
          "nullable": true,
          "unique": false,
          "references": null,
          "constraints": "UTC Z; 원천 활동 시각은 OffsetTimestamp 사용"
        },
        {
          "name": "nextPlannedAt",
          "type": "Timestamp",
          "required": true,
          "nullable": true,
          "unique": false,
          "references": null,
          "constraints": "UTC Z; 원천 활동 시각은 OffsetTimestamp 사용"
        },
        {
          "name": "scheduleState",
          "type": "Enum",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "허용값 이외 거절",
          "allowed_values": [
            "PENDING",
            "ACTIVE",
            "PAUSED",
            "FAILED",
            "REMOVED"
          ]
        },
        {
          "name": "configurationRevision",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "등록에 적용된 유효 설정 개정"
        }
      ],
      "constraints": [
        "configurationId+jobPurpose별 활성 등록 최대 하나",
        "PAUSED/REMOVED는 nextPlannedAt=null; 미등록은 실행 성공 아님"
      ],
      "relationships": [
        {
          "field": "configurationId",
          "target": "RuntimeConfiguration",
          "direction": "source_to_target",
          "source_cardinality": "0..*",
          "target_cardinality": "1",
          "kind": "many_to_one"
        }
      ]
    },
    {
      "name": "ExecutionRecord",
      "owner": "OperationControl",
      "description": "예약·즉시·복구 실행 및 소유자별 결과 집계",
      "identifier": "executionId",
      "attributes": [
        {
          "name": "executionId",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": "해당 엔티티 전체",
          "references": null,
          "constraints": "원 소유 컴포넌트가 발급하며 수명 동안 불변"
        },
        {
          "name": "scheduleId",
          "type": "Id",
          "required": true,
          "nullable": true,
          "unique": false,
          "references": "ScheduleRegistration",
          "constraints": "삭제 연쇄 없음; 정확한 식별자만 참조"
        },
        {
          "name": "triggerSource",
          "type": "Enum",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "허용값 이외 거절",
          "allowed_values": [
            "SCHEDULED",
            "IMMEDIATE",
            "RECOVERY",
            "MAINTENANCE"
          ]
        },
        {
          "name": "startedAt",
          "type": "Timestamp",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "UTC Z; 원천 활동 시각은 OffsetTimestamp 사용"
        },
        {
          "name": "finishedAt",
          "type": "Timestamp",
          "required": true,
          "nullable": true,
          "unique": false,
          "references": null,
          "constraints": "UTC Z; 원천 활동 시각은 OffsetTimestamp 사용"
        },
        {
          "name": "childWorkRefs",
          "type": "List<WorkRef>",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "소유 컴포넌트·작업/버전·현재 결과·마지막 성공·오류 참조"
        },
        {
          "name": "executionOutcome",
          "type": "Enum",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "허용값 이외 거절",
          "allowed_values": [
            "RUNNING",
            "SUCCESS",
            "PARTIAL",
            "FAILED",
            "BLOCKED",
            "OUTCOME_UNKNOWN",
            "DUPLICATE_SUPPRESSED",
            "INTERRUPTED"
          ]
        },
        {
          "name": "recoveryHint",
          "type": "Text",
          "required": true,
          "nullable": true,
          "unique": false,
          "references": null,
          "constraints": "미완료 작업·원인·다음 조치; 비밀/원문 없음"
        },
        {
          "name": "workKey",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "사용자+PC+jobPurpose의 중복 실행 배제 범위"
        }
      ],
      "constraints": [
        "finishedAt은 종료 결과 때만 값",
        "하위 일부 실패/미확인을 전체 SUCCESS로 집계 금지"
      ],
      "relationships": [
        {
          "field": "scheduleId",
          "target": "ScheduleRegistration",
          "direction": "source_to_target",
          "source_cardinality": "0..*",
          "target_cardinality": "0..1",
          "kind": "many_to_one"
        }
      ]
    },
    {
      "name": "MaintenanceRequest",
      "owner": "OperationControl",
      "description": "제거·삭제·보존 정리의 확인된 영향 요청",
      "identifier": "maintenanceRequestId",
      "attributes": [
        {
          "name": "maintenanceRequestId",
          "type": "Id",
          "required": true,
          "nullable": false,
          "unique": "해당 엔티티 전체",
          "references": null,
          "constraints": "원 소유 컴포넌트가 발급하며 수명 동안 불변"
        },
        {
          "name": "requestedAt",
          "type": "Timestamp",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "UTC Z; 원천 활동 시각은 OffsetTimestamp 사용"
        },
        {
          "name": "requestPurpose",
          "type": "Enum",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "허용값 이외 거절",
          "allowed_values": [
            "UNINSTALL",
            "DELETE_DATA",
            "RETENTION_CLEANUP",
            "PLAN_DISPOSITION"
          ]
        },
        {
          "name": "affectedObjectRefs",
          "type": "Set<WorkRef>",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "소유자와 로컬/원격/일정 범위 구별"
        },
        {
          "name": "confirmedImpact",
          "type": "Impact",
          "required": true,
          "nullable": true,
          "unique": false,
          "references": null,
          "constraints": "동일 범위에 사용자 확인 근거; 미확인은 null"
        },
        {
          "name": "ownerOutcomes",
          "type": "List<WorkRef>",
          "required": true,
          "nullable": false,
          "unique": false,
          "references": null,
          "constraints": "소유자별 대기/성공/실패/미확인; 제거와 데이터 삭제 구별"
        }
      ],
      "constraints": [
        "영향 확대 시 기존 확인 재사용 금지; 각 소유자만 자료 변경"
      ],
      "relationships": []
    }
  ]
}
```

설치 및 설정 상태는 RuntimeConfiguration, 등록 관측은 ScheduleRegistration, 진행 중인 작업은 ExecutionRecord, 확인한 제거 대상과 각 결과는 MaintenanceRequest가 나타낸다.
