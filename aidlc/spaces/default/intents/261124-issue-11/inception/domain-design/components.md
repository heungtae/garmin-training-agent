# #11 도메인 구성

[승인된 U2-L01](../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/logical-components.md#u2-l01)을 [사용자 스토리](../user-stories/stories.md)와 [요구사항](../requirements-analysis/requirements.md)에 연결한다. 아래 호출은 승인 설계의 목표 경계다. #11은 경계를 코드 구조에 반영하고 설치 수명주기 및 수동 백그라운드 프로세스 시작·중지·기본 제거를 구현한다. #11은 systemd 서비스·타이머를 등록하거나 검증하지 않는다. 목적별 예약, 로그아웃 중 실행, 부팅 후 자동 시작, 절전 복귀는 후속 요구로 남긴다. 공유 교환 계약은 [U1의 C01 고정 계약](../../../261115-garmin-design/inception/contract-design/contract-summary.md)에 따르며 이 작업에서 버전이나 필드를 변경하지 않는다.

## Component Catalogue

```yaml
{
  "components": [
    {
      "name": "OperationControl",
      "summary": "설치 설정과 백그라운드 실행 수명주기 및 처리 조정",
      "behaviour": "#11에서는 설치·초기화와 일반 사용자의 수동 백그라운드 프로세스 시작·중지·기본 제거를 조정한다. 이번 실행의 준비 신호와 프로세스 상태를 관측한 뒤에만 시작 성공을 반환하고, 확인한 대상의 정상 종료 뒤 실행 부재를 확인한다. 시작 성공·실행 중 상태는 예약 등록이나 예약 준비 성공을 뜻하지 않는다. 후속 작업은 목적별 실행 주기와 로그아웃·재부팅·절전 복귀 동작을 별도로 구현하며, 예약 준비는 유효 설정과 실제 등록 확인이 모두 있을 때만 표시한다. 같은 PC의 중복 작업을 제어하고 자식 처리의 성공을 추정하지 않고 반환된 상태를 집계한다. 삭제·취소는 확인된 영향 범위의 요청으로 소유자에게 전달한다.",
      "responsibilities": [
        "#11 설치·초기화 및 백그라운드 프로세스 수동 시작·중지·기본 제거",
        "이번 실행의 준비 신호·소유·종료 결과 관측과 중복 실행 제어",
        "후속 목적별 예약·복귀 실행 및 결과 집계",
        "유지보수 영향 범위 확인과 자료 소유자 결과 조정"
      ],
      "depends_on": [
        {
          "component": "DataAccessPolicy",
          "interaction": "연결·공유·보존 정책 설정 및 상태 조회",
          "style": "sync"
        },
        {
          "component": "ActivityCollection",
          "interaction": "수집 및 누락 구간 재검사",
          "style": "sync"
        },
        {
          "component": "AnalysisPublication",
          "interaction": "요약 갱신·대상별 게시·상태 조회",
          "style": "sync"
        },
        {
          "component": "PlanAdmission",
          "interaction": "계획 확인·검증·폐기/교체 요청 확인",
          "style": "sync"
        },
        {
          "component": "PlanEvaluation",
          "interaction": "평가 재시도와 상태 조회",
          "style": "sync"
        },
        {
          "component": "CalendarDelivery",
          "interaction": "일정 게시·취소·복구와 상태 조회",
          "style": "sync"
        }
      ],
      "external_dependencies": [
        {
          "name": "Ubuntu 프로세스 실행, 설치 경로 및 로컬 저장",
          "kind": "other",
          "purpose": "#11의 수동 백그라운드 프로세스 수명주기·설치·보존 경계. systemd 등록은 포함하지 않음"
        }
      ],
      "entities": [
        {
          "name": "RuntimeConfiguration",
          "identifier": "configurationId",
          "attributes": [
            "configurationId",
            "timezone",
            "collectionScope",
            "initialCollectionPeriod",
            "collectionInterval",
            "planCheckInterval",
            "connectionIds",
            "analysisTargets",
            "planInboxConnectionId",
            "calendarDefaults",
            "configurationRevision",
            "installationState"
          ],
          "references": [
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "connectionIds"
            },
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "analysisTargets"
            },
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "planInboxConnectionId"
            }
          ]
        },
        {
          "name": "ScheduleRegistration",
          "identifier": "scheduleId",
          "attributes": [
            "scheduleId",
            "configurationId",
            "jobPurpose",
            "registeredAt",
            "lastTriggeredAt",
            "nextPlannedAt",
            "scheduleState",
            "configurationRevision"
          ],
          "references": []
        },
        {
          "name": "ExecutionRecord",
          "identifier": "executionId",
          "attributes": [
            "executionId",
            "scheduleId",
            "triggerSource",
            "startedAt",
            "finishedAt",
            "childWorkRefs",
            "executionOutcome",
            "recoveryHint",
            "workKey"
          ],
          "references": []
        },
        {
          "name": "MaintenanceRequest",
          "identifier": "maintenanceRequestId",
          "attributes": [
            "maintenanceRequestId",
            "requestedAt",
            "requestPurpose",
            "affectedObjectRefs",
            "confirmedImpact",
            "ownerOutcomes"
          ],
          "references": []
        }
      ],
      "dependents": []
    },
    {
      "name": "DataAccessPolicy",
      "summary": "외부 연결과 비밀 참조 및 공유·보존 정책",
      "behaviour": "서비스별 연결 권한·비공개 대상·공유 목적과 허용 범위를 관리한다. 인증정보는 보호 수단의 참조로 다루고 문서·로그에 노출하지 않는다. 동의 전 또는 정책 최신성/허용 여부를 확인할 수 없으면 관련 신규 전송을 보류한다. 보존 기간 미설정 시 자동 삭제를 허용하지 않는다.",
      "responsibilities": [
        "연결·인증 참조와 권한 상태 관리",
        "서비스별 공유 동의와 금지 필드 판단",
        "보존 정책과 허용 범위 조회"
      ],
      "depends_on": [],
      "external_dependencies": [
        {
          "name": "보호 자격 참조·로컬 저장",
          "kind": "other",
          "purpose": "승인된 소유 모듈의 어댑터 경계"
        }
      ],
      "entities": [
        {
          "name": "ServiceConnection",
          "identifier": "connectionId",
          "attributes": [
            "connectionId",
            "serviceName",
            "connectionRole",
            "accountReference",
            "targetReference",
            "credentialReferenceId",
            "permissionSummary",
            "connectionState",
            "checkedAt",
            "endpointReference",
            "modelReference",
            "qualificationEvidence"
          ],
          "references": []
        },
        {
          "name": "CredentialReference",
          "identifier": "credentialReferenceId",
          "attributes": [
            "credentialReferenceId",
            "protectedStoreReference",
            "serviceName",
            "registeredAt",
            "rotationState"
          ],
          "references": []
        },
        {
          "name": "SharingConsent",
          "identifier": "consentId",
          "attributes": [
            "consentId",
            "connectionId",
            "purpose",
            "allowedFields",
            "excludedFields",
            "consentRevision",
            "confirmedAt",
            "withdrawnAt",
            "policyDigest",
            "verificationEvidence"
          ],
          "references": []
        },
        {
          "name": "RetentionPolicy",
          "identifier": "retentionPolicyId",
          "attributes": [
            "retentionPolicyId",
            "dataScope",
            "retentionPeriod",
            "configuredAt",
            "deletionImpactPolicy",
            "remoteRecoveryLimit"
          ],
          "references": []
        }
      ],
      "dependents": [
        {
          "component": "OperationControl",
          "interaction": "연결·공유·보존 정책 설정 및 상태 조회"
        },
        {
          "component": "ActivityCollection",
          "interaction": "Garmin 연결·수집 허용 범위·인증 참조 확인"
        },
        {
          "component": "AnalysisPublication",
          "interaction": "저장소 연결·비공개·허용 필드·보존 정책 확인"
        },
        {
          "component": "PlanAdmission",
          "interaction": "Drive 읽기 권한·사용자 범위·허용 행위 정책 확인"
        },
        {
          "component": "PlanEvaluation",
          "interaction": "LLM 연결·인증 참조·목적별 공유 필드 확인"
        },
        {
          "component": "CalendarDelivery",
          "interaction": "대상 캘린더 권한·허용 필드 확인"
        }
      ]
    },
    {
      "name": "ActivityCollection",
      "summary": "Garmin 운동 사실과 수집 진행 상태",
      "behaviour": "허용된 목록·상세·수정 기록을 수집해 로컬에 확정한다. 외부 운동 식별자와 종목·단위·출처를 보존하며 누락과 실제 0을 구분한다. 유효 운동은 보존하고 실패/미완료 항목은 수집 범위에서 구분하여 재개한다. 원천 수정과 외부 게시 사본 충돌을 혼동하지 않는다.",
      "responsibilities": [
        "운동 기록의 신규·수정 수집과 정규화",
        "중복 운동 방지 및 수집 커서 확정",
        "부분 오류·제한·누락 범위 보존"
      ],
      "depends_on": [
        {
          "component": "DataAccessPolicy",
          "interaction": "Garmin 연결·수집 허용 범위·인증 참조 확인",
          "style": "sync"
        }
      ],
      "external_dependencies": [
        {
          "name": "Garmin HTTP·SQLite",
          "kind": "other",
          "purpose": "승인된 소유 모듈의 어댑터 경계"
        }
      ],
      "entities": [
        {
          "name": "ActivityRecord",
          "identifier": "activityId",
          "attributes": [
            "activityId",
            "sourceActivityId",
            "sourceConnectionId",
            "sport",
            "startedAt",
            "sourceTimezone",
            "measurements",
            "sourceRevision",
            "collectedAt",
            "completeness",
            "sourceRevisionEvidence"
          ],
          "references": [
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "sourceConnectionId"
            }
          ]
        },
        {
          "name": "CollectionCursor",
          "identifier": "collectionCursorId",
          "attributes": [
            "collectionCursorId",
            "sourceConnectionId",
            "requestedPeriod",
            "confirmedPosition",
            "pendingRanges",
            "lastSuccessfulAt",
            "cursorState"
          ],
          "references": [
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "sourceConnectionId"
            }
          ]
        },
        {
          "name": "CollectionIssue",
          "identifier": "collectionIssueId",
          "attributes": [
            "collectionIssueId",
            "collectionCursorId",
            "sourceActivityReference",
            "issueCategory",
            "observedAt",
            "retryState",
            "userAction"
          ],
          "references": []
        }
      ],
      "dependents": [
        {
          "component": "OperationControl",
          "interaction": "수집 및 누락 구간 재검사"
        },
        {
          "component": "AnalysisPublication",
          "interaction": "확정 운동과 변경·수집 완전성 조회"
        },
        {
          "component": "PlanAdmission",
          "interaction": "안전 검증에 필요한 허용 운동 근거와 수정 상태 조회"
        }
      ]
    },
    {
      "name": "AnalysisPublication",
      "summary": "분석 산출물과 GitHub·Drive 독립 게시",
      "behaviour": "확정 운동 자료에서 종목별 기간 요약·구조화 자료를 재생성하고 원천·기간·버전·불완전성을 표시한다. 로컬 산출물을 먼저 확정한 뒤 대상별 허용 필드만 게시하며 성공·실패·미확인과 충돌을 독립 보존한다. 목표·계획 전달 파일을 덮어쓰지 않는다.",
      "responsibilities": [
        "기간별 분석 요약과 탐색 자료 생성",
        "원천 수정에 따른 산출물 갱신",
        "GitHub·Drive 분석 자료의 독립 게시·중복·충돌 처리"
      ],
      "depends_on": [
        {
          "component": "ActivityCollection",
          "interaction": "확정 운동과 변경·수집 완전성 조회",
          "style": "sync"
        },
        {
          "component": "DataAccessPolicy",
          "interaction": "저장소 연결·비공개·허용 필드·보존 정책 확인",
          "style": "sync"
        }
      ],
      "external_dependencies": [
        {
          "name": "GitHub/Drive HTTP·SQLite·파생 JSON",
          "kind": "other",
          "purpose": "승인된 소유 모듈의 어댑터 경계"
        }
      ],
      "entities": [
        {
          "name": "AnalysisSnapshot",
          "identifier": "analysisSnapshotId",
          "attributes": [
            "analysisSnapshotId",
            "activityRevisionReferences",
            "period",
            "timezone",
            "sportSummaries",
            "structuredData",
            "sourceMetadata",
            "schemaVersion",
            "generatedAt",
            "completeness",
            "projection",
            "sourceSnapshotRef",
            "contentDigest"
          ],
          "references": [
            {
              "entity": "ActivityRecord",
              "owned_by": "ActivityCollection",
              "relationship": "activityRevisionReferences"
            }
          ]
        },
        {
          "name": "RepositoryPublication",
          "identifier": "repositoryPublicationId",
          "attributes": [
            "repositoryPublicationId",
            "analysisSnapshotId",
            "connectionId",
            "consentRevision",
            "remoteObjectReferences",
            "publicationState",
            "createdAt",
            "updatedAt",
            "lastConfirmedAt",
            "expectedContentReference",
            "effectiveCompleteness"
          ],
          "references": [
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "connectionId"
            }
          ]
        },
        {
          "name": "RepositoryConflict",
          "identifier": "repositoryConflictId",
          "attributes": [
            "repositoryConflictId",
            "repositoryPublicationId",
            "localRevision",
            "remoteRevision",
            "remoteChangeSummary",
            "detectedAt",
            "resolutionRequest"
          ],
          "references": [
            {
              "entity": "MaintenanceRequest",
              "owned_by": "OperationControl",
              "relationship": "resolutionRequest"
            }
          ]
        }
      ],
      "dependents": [
        {
          "component": "OperationControl",
          "interaction": "요약 갱신·대상별 게시·상태 조회"
        },
        {
          "component": "PlanEvaluation",
          "interaction": "평가에 사용 가능한 분석 스냅샷 조회"
        }
      ]
    },
    {
      "name": "PlanAdmission",
      "summary": "Drive 자료 수신과 승인 근거 검증·게시 적격 판단",
      "behaviour": "수신 자료를 불신 데이터로 처리하고 완전성·버전·허용 행위·사용자 승인 근거와 안전 기준을 검사한다. 검증한 내용의 스냅샷과 판정 근거를 로컬에 보존하며 미확인·부분 작성·동시 변경·구버전은 보류한다. 파일의 approved 표기나 LLM 응답을 승인으로 인정하지 않는다. 폐기·교체·취소도 승인된 적용 범위를 검사한다.",
      "responsibilities": [
        "Drive 계획·승인/처분 자료 확인과 충돌 감지",
        "검증된 정확한 내용·승인 근거·안전 판정의 로컬 보존",
        "게시 전 최신 적격성 재확인과 폐기·교체·취소 검증"
      ],
      "depends_on": [
        {
          "component": "ActivityCollection",
          "interaction": "안전 검증에 필요한 허용 운동 근거와 수정 상태 조회",
          "style": "sync"
        },
        {
          "component": "DataAccessPolicy",
          "interaction": "Drive 읽기 권한·사용자 범위·허용 행위 정책 확인",
          "style": "sync"
        }
      ],
      "external_dependencies": [
        {
          "name": "Drive 수신·검증기·SQLite·보호 파일",
          "kind": "other",
          "purpose": "승인된 소유 모듈의 어댑터 경계"
        }
      ],
      "entities": [
        {
          "name": "ReceivedPlanArtifact",
          "identifier": "receivedPlanArtifactId",
          "attributes": [
            "receivedPlanArtifactId",
            "remoteObjectReference",
            "remoteRevision",
            "receivedAt",
            "rawContentReference",
            "sourceVersionReference",
            "completeness",
            "conflictSummary",
            "sourceInstructionReference",
            "receptionState"
          ],
          "references": []
        },
        {
          "name": "ApprovalProof",
          "identifier": "approvalProofId",
          "attributes": [
            "approvalProofId",
            "receivedPlanArtifactId",
            "sourceDeclarationReference",
            "verifiedUserReference",
            "verifiedContentReference",
            "approvalScope",
            "verificationBasis",
            "verifiedAt"
          ],
          "references": []
        },
        {
          "name": "AdmittedPlanSnapshot",
          "identifier": "admittedPlanSnapshotId",
          "attributes": [
            "admittedPlanSnapshotId",
            "sourcePlanVersionReference",
            "contentReference",
            "approvalProofId",
            "goalSnapshot",
            "sessionSnapshots",
            "sourceDataReferences",
            "admittedAt",
            "planPayload",
            "previousPlanDigest"
          ],
          "references": [
            {
              "entity": "ActivityRecord",
              "owned_by": "ActivityCollection",
              "relationship": "sourceDataReferences"
            }
          ]
        },
        {
          "name": "AdmissionAssessment",
          "identifier": "admissionAssessmentId",
          "attributes": [
            "admissionAssessmentId",
            "admittedPlanSnapshotId",
            "receivedPlanArtifactId",
            "validationPolicyReference",
            "sourceDataRevisionReferences",
            "assessmentOutcome",
            "blockingReasons",
            "assessedAt",
            "evaluationEvidenceReference",
            "checkContext"
          ],
          "references": [
            {
              "entity": "ActivityRecord",
              "owned_by": "ActivityCollection",
              "relationship": "sourceDataRevisionReferences"
            },
            {
              "entity": "EvaluationResult",
              "owned_by": "PlanEvaluation",
              "relationship": "evaluationEvidenceReference"
            }
          ]
        },
        {
          "name": "AdmittedPlanDisposition",
          "identifier": "admittedPlanDispositionId",
          "attributes": [
            "admittedPlanDispositionId",
            "affectedPlanSnapshotReference",
            "replacementSnapshotReference",
            "sourceRequestReference",
            "verifiedApprovalReference",
            "confirmedImpact",
            "dispositionAssessment",
            "assessedAt"
          ],
          "references": []
        }
      ],
      "dependents": [
        {
          "component": "OperationControl",
          "interaction": "계획 확인·검증·폐기/교체 요청 확인"
        },
        {
          "component": "PlanEvaluation",
          "interaction": "검증 스냅샷과 적격 판단 조회"
        },
        {
          "component": "CalendarDelivery",
          "interaction": "평가 근거를 전달하여 게시 직전 적격 버전·승인 근거와 변경/취소 범위 확인"
        }
      ]
    },
    {
      "name": "PlanEvaluation",
      "summary": "허용 자료에 대한 LLM 평가와 조정 제안",
      "behaviour": "검증 스냅샷과 허용된 분석 자료를 사용해 원격 또는 로컬/사설 LLM을 평가한다. 결과의 형식·근거·한계를 검사하고 잘못된 수치를 적용하지 않는다. 결과는 평가/제안 상태로 보존하며 계획·승인·게시 상태를 직접 바꾸지 않는다. 오류·타임아웃·금지 전송은 별도로 남긴다.",
      "responsibilities": [
        "평가 요청과 사용 입력 버전 보존",
        "원격 및 로컬/사설 연결 유형 평가·오류 처리",
        "결과 검증·불확실성·조정 제안과 실패 기록"
      ],
      "depends_on": [
        {
          "component": "PlanAdmission",
          "interaction": "검증 스냅샷과 적격 판단 조회",
          "style": "sync"
        },
        {
          "component": "AnalysisPublication",
          "interaction": "평가에 사용 가능한 분석 스냅샷 조회",
          "style": "sync"
        },
        {
          "component": "DataAccessPolicy",
          "interaction": "LLM 연결·인증 참조·목적별 공유 필드 확인",
          "style": "sync"
        }
      ],
      "external_dependencies": [
        {
          "name": "OpenAI HTTP 후보·로컬/사설 경계·SQLite",
          "kind": "other",
          "purpose": "승인된 소유 모듈의 어댑터 경계"
        }
      ],
      "entities": [
        {
          "name": "EvaluationRequest",
          "identifier": "evaluationRequestId",
          "attributes": [
            "evaluationRequestId",
            "admittedPlanSnapshotId",
            "analysisSnapshotReferences",
            "connectionId",
            "modelReference",
            "consentRevision",
            "requestInputReference",
            "requestedAt",
            "requestContext",
            "requestState"
          ],
          "references": [
            {
              "entity": "AdmittedPlanSnapshot",
              "owned_by": "PlanAdmission",
              "relationship": "admittedPlanSnapshotId"
            },
            {
              "entity": "AnalysisSnapshot",
              "owned_by": "AnalysisPublication",
              "relationship": "analysisSnapshotReferences"
            },
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "connectionId"
            }
          ]
        },
        {
          "name": "EvaluationResult",
          "identifier": "evaluationResultId",
          "attributes": [
            "evaluationResultId",
            "evaluationRequestId",
            "evaluatedContentReference",
            "evaluationOutcome",
            "findings",
            "proposedAdjustments",
            "evidenceReferences",
            "assumptions",
            "limitations",
            "completedAt",
            "failureReason",
            "assessment"
          ],
          "references": []
        }
      ],
      "dependents": [
        {
          "component": "OperationControl",
          "interaction": "평가 재시도와 상태 조회"
        },
        {
          "component": "CalendarDelivery",
          "interaction": "동일 버전 평가 요청·결과/실패 조회"
        }
      ]
    },
    {
      "name": "CalendarDelivery",
      "summary": "검증 계획의 Calendar 반영과 연결·충돌·복구",
      "behaviour": "현재 적격한 정확한 승인 스냅샷의 세션만 허용 캘린더에 반영한다. 평가 실패는 고지하고 기존 승인·형식·안전 검증 통과 버전을 변경 없이 게시할 수 있으나 오류 평가 결과나 미승인 조정안은 적용하지 않는다. 사용자 수정과 원격 결과 미확인은 대조·보류하며 세션별 중복·부분 성공·취소를 추적한다.",
      "responsibilities": [
        "게시 요청과 캘린더 세션 연결의 로컬 보존",
        "검증 버전 세션의 생성·갱신·취소와 중복 방지",
        "사용자 수정 충돌·부분 실패·응답 유실 복구"
      ],
      "depends_on": [
        {
          "component": "PlanAdmission",
          "interaction": "평가 근거를 전달하여 게시 직전 적격 버전·승인 근거와 변경/취소 범위 확인",
          "style": "sync"
        },
        {
          "component": "PlanEvaluation",
          "interaction": "동일 버전 평가 요청·결과/실패 조회",
          "style": "sync"
        },
        {
          "component": "DataAccessPolicy",
          "interaction": "대상 캘린더 권한·허용 필드 확인",
          "style": "sync"
        }
      ],
      "external_dependencies": [
        {
          "name": "Calendar HTTP·시간대/시계·SQLite",
          "kind": "other",
          "purpose": "승인된 소유 모듈의 어댑터 경계"
        }
      ],
      "entities": [
        {
          "name": "PublicationIntent",
          "identifier": "publicationIntentId",
          "attributes": [
            "publicationIntentId",
            "admittedPlanSnapshotId",
            "sourceSessionReference",
            "calendarConnectionId",
            "admissionAssessmentReference",
            "evaluationResultReference",
            "requestedEffect",
            "confirmedImpact",
            "intentState",
            "fixedEventId",
            "expectedContentReference",
            "effectContext"
          ],
          "references": [
            {
              "entity": "AdmittedPlanSnapshot",
              "owned_by": "PlanAdmission",
              "relationship": "admittedPlanSnapshotId"
            },
            {
              "entity": "ServiceConnection",
              "owned_by": "DataAccessPolicy",
              "relationship": "calendarConnectionId"
            },
            {
              "entity": "AdmissionAssessment",
              "owned_by": "PlanAdmission",
              "relationship": "admissionAssessmentReference"
            },
            {
              "entity": "EvaluationResult",
              "owned_by": "PlanEvaluation",
              "relationship": "evaluationResultReference"
            }
          ]
        },
        {
          "name": "CalendarBinding",
          "identifier": "calendarBindingId",
          "attributes": [
            "calendarBindingId",
            "publicationIntentId",
            "sourcePlanReference",
            "sourceSessionReference",
            "remoteEventReference",
            "lastConfirmedRemoteRevision",
            "lastAppliedContentReference",
            "bindingState",
            "intentHistory"
          ],
          "references": []
        },
        {
          "name": "DeliveryAttempt",
          "identifier": "deliveryAttemptId",
          "attributes": [
            "deliveryAttemptId",
            "publicationIntentId",
            "calendarBindingId",
            "startedAt",
            "finishedAt",
            "remoteOutcome",
            "retryState",
            "failureReason",
            "attemptKind",
            "expectedRemoteRevision"
          ],
          "references": []
        },
        {
          "name": "CalendarConflict",
          "identifier": "calendarConflictId",
          "attributes": [
            "calendarConflictId",
            "calendarBindingId",
            "expectedContentReference",
            "observedRemoteRevision",
            "userChangeSummary",
            "detectedAt",
            "resolutionRequest"
          ],
          "references": [
            {
              "entity": "MaintenanceRequest",
              "owned_by": "OperationControl",
              "relationship": "resolutionRequest"
            }
          ]
        }
      ],
      "dependents": [
        {
          "component": "OperationControl",
          "interaction": "일정 게시·취소·복구와 상태 조회"
        }
      ]
    }
  ]
}
```

## Component Diagram

```mermaid
graph TD
  OperationControl[OperationControl]
  DataAccessPolicy[DataAccessPolicy]
  ActivityCollection[ActivityCollection]
  AnalysisPublication[AnalysisPublication]
  PlanAdmission[PlanAdmission]
  PlanEvaluation[PlanEvaluation]
  CalendarDelivery[CalendarDelivery]
  OperationControl -->|연결·공유·보존 정책 설정 및 상태 조회| DataAccessPolicy
  OperationControl -->|수집 및 누락 구간 재검사| ActivityCollection
  OperationControl -->|요약 갱신·대상별 게시·상태 조회| AnalysisPublication
  OperationControl -->|계획 확인·검증·폐기/교체 요청 확인| PlanAdmission
  OperationControl -->|평가 재시도와 상태 조회| PlanEvaluation
  OperationControl -->|일정 게시·취소·복구와 상태 조회| CalendarDelivery
  ActivityCollection -->|Garmin 연결·수집 허용 범위·인증 참조 확인| DataAccessPolicy
  AnalysisPublication -->|확정 운동과 변경·수집 완전성 조회| ActivityCollection
  AnalysisPublication -->|저장소 연결·비공개·허용 필드·보존 정책 확인| DataAccessPolicy
  PlanAdmission -->|안전 검증에 필요한 허용 운동 근거와 수정 상태 조회| ActivityCollection
  PlanAdmission -->|Drive 읽기 권한·사용자 범위·허용 행위 정책 확인| DataAccessPolicy
  PlanEvaluation -->|검증 스냅샷과 적격 판단 조회| PlanAdmission
  PlanEvaluation -->|평가에 사용 가능한 분석 스냅샷 조회| AnalysisPublication
  PlanEvaluation -->|LLM 연결·인증 참조·목적별 공유 필드 확인| DataAccessPolicy
  CalendarDelivery -->|평가 근거를 전달하여 게시 직전 적격 버전·승인 근거와 변경/취소 범위 확인| PlanAdmission
  CalendarDelivery -->|동일 버전 평가 요청·결과/실패 조회| PlanEvaluation
  CalendarDelivery -->|대상 캘린더 권한·허용 필드 확인| DataAccessPolicy
```

텍스트 대체는 아래 표의 호출 대상 열에 있다.

## Component Summary

| 모듈 | 호출 대상 | 호출자 | #11 범위 | 후속 구현 |
|---|---|---|---|---|
| OperationControl | DataAccessPolicy, ActivityCollection, AnalysisPublication, PlanAdmission, PlanEvaluation, CalendarDelivery | 없음 | 모듈·CLI·설치·초기화·수동 백그라운드 시작·중지·기본 제거 경계. 실행 성공은 예약 등록 성공을 뜻하지 않으며 systemd 등록은 제외 | CLI 설정, 목적별 예약, 로그아웃·부팅·절전 복귀와 예약 등록 확인 |
| DataAccessPolicy | 없음 | OperationControl, ActivityCollection, AnalysisPublication, PlanAdmission, PlanEvaluation, CalendarDelivery | 모듈 및 어댑터 경계 | 외부 연결과 비밀 참조 및 공유·보존 정책의 후속 기능 |
| ActivityCollection | DataAccessPolicy | OperationControl, AnalysisPublication, PlanAdmission | 모듈 및 어댑터 경계 | Garmin 운동 사실과 수집 진행 상태의 후속 기능 |
| AnalysisPublication | ActivityCollection, DataAccessPolicy | OperationControl, PlanEvaluation | 모듈 및 어댑터 경계 | 분석 산출물과 GitHub·Drive 독립 게시의 후속 기능 |
| PlanAdmission | ActivityCollection, DataAccessPolicy | OperationControl, PlanEvaluation, CalendarDelivery | 모듈 및 어댑터 경계 | Drive 자료 수신과 승인 근거 검증·게시 적격 판단의 후속 기능 |
| PlanEvaluation | PlanAdmission, AnalysisPublication, DataAccessPolicy | OperationControl, CalendarDelivery | 모듈 및 어댑터 경계 | 허용 자료에 대한 LLM 평가와 조정 제안의 후속 기능 |
| CalendarDelivery | PlanAdmission, PlanEvaluation, DataAccessPolicy | OperationControl | 모듈 및 어댑터 경계 | 검증 계획의 Calendar 반영과 연결·충돌·복구의 후속 기능 |

## Entity Ownership

| 엔티티 | 소유자 | 식별자 | 속성 | 타 소유자 참조 |
|---|---|---|---|---|
| RuntimeConfiguration | OperationControl | configurationId | configurationId, timezone, collectionScope, initialCollectionPeriod, collectionInterval, planCheckInterval, connectionIds, analysisTargets, planInboxConnectionId, calendarDefaults, configurationRevision, installationState | ServiceConnection, ServiceConnection, ServiceConnection |
| ScheduleRegistration | OperationControl | scheduleId | scheduleId, configurationId, jobPurpose, registeredAt, lastTriggeredAt, nextPlannedAt, scheduleState, configurationRevision | 없음 |
| ExecutionRecord | OperationControl | executionId | executionId, scheduleId, triggerSource, startedAt, finishedAt, childWorkRefs, executionOutcome, recoveryHint, workKey | 없음 |
| MaintenanceRequest | OperationControl | maintenanceRequestId | maintenanceRequestId, requestedAt, requestPurpose, affectedObjectRefs, confirmedImpact, ownerOutcomes | 없음 |
| ServiceConnection | DataAccessPolicy | connectionId | connectionId, serviceName, connectionRole, accountReference, targetReference, credentialReferenceId, permissionSummary, connectionState, checkedAt, endpointReference, modelReference, qualificationEvidence | 없음 |
| CredentialReference | DataAccessPolicy | credentialReferenceId | credentialReferenceId, protectedStoreReference, serviceName, registeredAt, rotationState | 없음 |
| SharingConsent | DataAccessPolicy | consentId | consentId, connectionId, purpose, allowedFields, excludedFields, consentRevision, confirmedAt, withdrawnAt, policyDigest, verificationEvidence | 없음 |
| RetentionPolicy | DataAccessPolicy | retentionPolicyId | retentionPolicyId, dataScope, retentionPeriod, configuredAt, deletionImpactPolicy, remoteRecoveryLimit | 없음 |
| ActivityRecord | ActivityCollection | activityId | activityId, sourceActivityId, sourceConnectionId, sport, startedAt, sourceTimezone, measurements, sourceRevision, collectedAt, completeness, sourceRevisionEvidence | ServiceConnection |
| CollectionCursor | ActivityCollection | collectionCursorId | collectionCursorId, sourceConnectionId, requestedPeriod, confirmedPosition, pendingRanges, lastSuccessfulAt, cursorState | ServiceConnection |
| CollectionIssue | ActivityCollection | collectionIssueId | collectionIssueId, collectionCursorId, sourceActivityReference, issueCategory, observedAt, retryState, userAction | 없음 |
| AnalysisSnapshot | AnalysisPublication | analysisSnapshotId | analysisSnapshotId, activityRevisionReferences, period, timezone, sportSummaries, structuredData, sourceMetadata, schemaVersion, generatedAt, completeness, projection, sourceSnapshotRef, contentDigest | ActivityRecord |
| RepositoryPublication | AnalysisPublication | repositoryPublicationId | repositoryPublicationId, analysisSnapshotId, connectionId, consentRevision, remoteObjectReferences, publicationState, createdAt, updatedAt, lastConfirmedAt, expectedContentReference, effectiveCompleteness | ServiceConnection |
| RepositoryConflict | AnalysisPublication | repositoryConflictId | repositoryConflictId, repositoryPublicationId, localRevision, remoteRevision, remoteChangeSummary, detectedAt, resolutionRequest | MaintenanceRequest |
| ReceivedPlanArtifact | PlanAdmission | receivedPlanArtifactId | receivedPlanArtifactId, remoteObjectReference, remoteRevision, receivedAt, rawContentReference, sourceVersionReference, completeness, conflictSummary, sourceInstructionReference, receptionState | 없음 |
| ApprovalProof | PlanAdmission | approvalProofId | approvalProofId, receivedPlanArtifactId, sourceDeclarationReference, verifiedUserReference, verifiedContentReference, approvalScope, verificationBasis, verifiedAt | 없음 |
| AdmittedPlanSnapshot | PlanAdmission | admittedPlanSnapshotId | admittedPlanSnapshotId, sourcePlanVersionReference, contentReference, approvalProofId, goalSnapshot, sessionSnapshots, sourceDataReferences, admittedAt, planPayload, previousPlanDigest | ActivityRecord |
| AdmissionAssessment | PlanAdmission | admissionAssessmentId | admissionAssessmentId, admittedPlanSnapshotId, receivedPlanArtifactId, validationPolicyReference, sourceDataRevisionReferences, assessmentOutcome, blockingReasons, assessedAt, evaluationEvidenceReference, checkContext | ActivityRecord, EvaluationResult |
| AdmittedPlanDisposition | PlanAdmission | admittedPlanDispositionId | admittedPlanDispositionId, affectedPlanSnapshotReference, replacementSnapshotReference, sourceRequestReference, verifiedApprovalReference, confirmedImpact, dispositionAssessment, assessedAt | 없음 |
| EvaluationRequest | PlanEvaluation | evaluationRequestId | evaluationRequestId, admittedPlanSnapshotId, analysisSnapshotReferences, connectionId, modelReference, consentRevision, requestInputReference, requestedAt, requestContext, requestState | AdmittedPlanSnapshot, AnalysisSnapshot, ServiceConnection |
| EvaluationResult | PlanEvaluation | evaluationResultId | evaluationResultId, evaluationRequestId, evaluatedContentReference, evaluationOutcome, findings, proposedAdjustments, evidenceReferences, assumptions, limitations, completedAt, failureReason, assessment | 없음 |
| PublicationIntent | CalendarDelivery | publicationIntentId | publicationIntentId, admittedPlanSnapshotId, sourceSessionReference, calendarConnectionId, admissionAssessmentReference, evaluationResultReference, requestedEffect, confirmedImpact, intentState, fixedEventId, expectedContentReference, effectContext | AdmittedPlanSnapshot, ServiceConnection, AdmissionAssessment, EvaluationResult |
| CalendarBinding | CalendarDelivery | calendarBindingId | calendarBindingId, publicationIntentId, sourcePlanReference, sourceSessionReference, remoteEventReference, lastConfirmedRemoteRevision, lastAppliedContentReference, bindingState, intentHistory | 없음 |
| DeliveryAttempt | CalendarDelivery | deliveryAttemptId | deliveryAttemptId, publicationIntentId, calendarBindingId, startedAt, finishedAt, remoteOutcome, retryState, failureReason, attemptKind, expectedRemoteRevision | 없음 |
| CalendarConflict | CalendarDelivery | calendarConflictId | calendarConflictId, calendarBindingId, expectedContentReference, observedRemoteRevision, userChangeSummary, detectedAt, resolutionRequest | MaintenanceRequest |

## External Dependencies

| 모듈 | 어댑터 경계 | #11 | 후속 |
|---|---|---|---|
| OperationControl | Ubuntu 프로세스 실행·설치 경로·로컬 저장 | 수동 백그라운드 프로세스 시작·중지·기본 제거, 실행 상태와 데이터 보존. systemd 등록·검증 제외 | 목적별 예약 실행과 등록 관측, 로그아웃·재부팅·절전 복귀 |
| DataAccessPolicy | 보호 자격 참조·로컬 저장 | 경계만 구성 | 실제 어댑터 동작 및 적격성 |
| ActivityCollection | Garmin HTTP·SQLite | 경계만 구성 | 실제 어댑터 동작 및 적격성 |
| AnalysisPublication | GitHub/Drive HTTP·SQLite·파생 JSON | 경계만 구성 | 실제 어댑터 동작 및 적격성 |
| PlanAdmission | Drive 수신·검증기·SQLite·보호 파일 | 경계만 구성 | 실제 어댑터 동작 및 적격성 |
| PlanEvaluation | OpenAI HTTP 후보·로컬/사설 경계·SQLite | 경계만 구성 | 실제 어댑터 동작 및 적격성 |
| CalendarDelivery | Calendar HTTP·시간대/시계·SQLite | 경계만 구성 | 실제 어댑터 동작 및 적격성 |

## Rationale

| 모듈 | 분리 근거 |
|---|---|
| OperationControl | #11의 설치와 수동 프로세스 수명주기, 후속 예약 실행 조정의 상태 쓰기와 실패 판정을 소유한다. 설치·시작 성공과 예약 등록 확인은 별도 결과다. |
| DataAccessPolicy | 외부 연결과 비밀 참조 및 공유·보존 정책의 상태 쓰기와 실패 판정을 해당 소유자에게 둔다. |
| ActivityCollection | Garmin 운동 사실과 수집 진행 상태의 상태 쓰기와 실패 판정을 해당 소유자에게 둔다. |
| AnalysisPublication | 분석 산출물과 GitHub·Drive 독립 게시의 상태 쓰기와 실패 판정을 해당 소유자에게 둔다. |
| PlanAdmission | Drive 자료 수신과 승인 근거 검증·게시 적격 판단의 상태 쓰기와 실패 판정을 해당 소유자에게 둔다. |
| PlanEvaluation | 허용 자료에 대한 LLM 평가와 조정 제안의 상태 쓰기와 실패 판정을 해당 소유자에게 둔다. |
| CalendarDelivery | 검증 계획의 Calendar 반영과 연결·충돌·복구의 상태 쓰기와 실패 판정을 해당 소유자에게 둔다. |

공유 자원을 이용해도 도메인 공동 쓰기를 허용하지 않는다. CalendarDelivery는 PlanAdmission에 최종 판정을 요청한다. U3 작성 자료는 기존 교환 계약으로 수신한다. [F01 설치·초기 설정·제거](../../../261115-garmin-design/construction/u2-linux-agent/functional-design/functional-spec.md#f01--설치초기-설정제거)에서 정한 예약 등록 결과와 CLI 실행 결과를 혼합하지 않는다. #11 기본 제거는 OperationControl의 MaintenanceRequest에 기록한 사용자의 확인 범위에 따라 새 수동 실행을 차단하고, 진행 중 작업과 미확인 효과는 완료로 간주하지 않는다. 데이터 삭제는 기본 제거와 분리된 별도 영향 확인을 요구하며, 각 자료 소유자가 자신의 삭제 결과를 반환한다. OperationControl은 그 결과를 집계할 뿐 자료 소유자를 대신해 삭제 성공을 판정하지 않는다.

