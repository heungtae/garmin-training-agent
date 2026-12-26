# #11 백그라운드 실행 개정 요구사항 승인

검토 대상은 같은 인텐트 `261124-issue-11`의 [요구사항](requirements.md), [승인 답변](requirements-analysis-questions.md), [추적 목록](traceability.json), [독립 검토](reviews/review-02.md)입니다. 범위 변경에 대한 앞선 승인 답변은 `A`, 포트폴리오 승인 ID는 `469a3621-75b3-428a-a3f6-eba314e4f1e2`입니다. 이 질문은 작성된 개정 요구사항을 검토하는 단계 승인입니다.

- FR1.1은 #11의 수동 백그라운드 시작·종료, 정상·오류·경합, 제거 전 범위 확인과 유효 데이터 보존을 다룹니다. systemd 서비스·타이머 등록과 Ubuntu systemd 등록·중단 검증은 #11에서 제외합니다.
- 목적별 예약·로그아웃 중 실행·부팅·절전 복귀는 후속 요구로 남습니다. #12의 저장·복구 경계, #14의 설정·실행 상태, #15의 대체 예약 방식·권한·실환경 검증의 접점을 기록했습니다.
- 기존 Code Generation R-05 차단과 NOT-READY는 보존합니다. 이번 요구사항 검토의 R-05는 시작 성공 관측 기준에 관한 별도 항목입니다. 제품 검증 증거는 아직 없습니다.

**Stage:** Requirements Analysis
**Review outcome:** Concerns remain for your decision.
**Changed upstream:** `aidlc/spaces/default/intents/261124-issue-11/inception/requirements-analysis/requirements-analysis-questions.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/requirements-analysis/requirements.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/requirements-analysis/traceability.json`
**Downstream artifacts requiring re-check:** `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/code-generation-plan.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/code-summary.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/unit-test-instructions.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/functional-design/entities.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/functional-design/functional-spec.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/functional-design/rules.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/functional-design/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/infrastructure-design/cicd-pipeline.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/infrastructure-design/infrastructure-specification.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/infrastructure-design/monitoring-design.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/infrastructure-design/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/logical-components.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/observability-design.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/performance-design.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/reliability-design.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/scalability-design.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/security-design.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/observability-requirements.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/performance-requirements.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/reliability-requirements.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/scalability-requirements.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/security-requirements.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/tech-stack-decisions.md`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/inception/contract-design/contract-summary.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/delivery-planning/bolt-plan.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/delivery-planning/delivery-planning-questions.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/delivery-planning/external-dependency-map.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/delivery-planning/risk-and-sequencing-rationale.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/delivery-planning/team-allocation.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/domain-design/components.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/domain-design/decisions.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/domain-design/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/inception/units-generation/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/inception/units-generation/unit-of-work-dependency.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/units-generation/unit-of-work-story-map.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/units-generation/unit-of-work.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/user-stories/personas.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/user-stories/stories.md`, `aidlc/spaces/default/intents/261124-issue-11/inception/user-stories/traceability.json`, `aidlc/spaces/default/intents/261124-issue-11/inception/user-stories/user-stories-assessment.md`
**Downstream reviews requiring re-check:** `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/code-generation-plan.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/functional-design/functional-spec.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/infrastructure-design/cicd-pipeline.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-design/security-design.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/nfr-requirements/security-requirements.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/inception/contract-design/contract-summary.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/inception/domain-design/components.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/inception/units-generation/unit-of-work.md#Review`, `aidlc/spaces/default/intents/261124-issue-11/inception/user-stories/stories.md#Review`

**Review artifact:** `aidlc/spaces/default/intents/261124-issue-11/inception/requirements-analysis/requirements.md`

| ID | Severity | Where | Status |
|---|---|---|---|
| R-01 | Major | requirements.md > FR1.1 및 Out of Scope | Accepted risk |
| R-02 | Major | requirements.md > Constraints 첫 번째 항목 | Accepted risk |
| R-03 | Minor | requirements.md > NFR11 및 Verification Depend... | Accepted risk |
| R-04 | Major | requirements.md > FR1.1 인수 조건 2–3 | New |
| R-05 | Minor | requirements.md > FR1.1 인수 조건 1 | New |

> R-01 Finding: ‘등록 실행을 중단한다’는 표현은 진행 중 작업을 강제 종료하는 것으로도 읽힌다. 승인된 F01 §5는 확인된 범위의 신규 예약 실행을 중단하고 진행 중 작업과 미확인 효과를 보존한다. 또한 ‘예약 실행 기능’의 제외 범위와 이슈에서 검증할 OS 등록·중단 경계가 선명하지 않다.

> R-01 Required action: F01 §5와 U2-S03을 연결하고 확인된 범위의 신규 실행 차단, 진행 중 작업과 미확인 효과 보존, 확인되지 않은 범위와 데이터 보존을 제거의 인수 기준으로 명시한다.

> R-02 Finding: 구현 범위의 핵심인 7개 모듈과 어댑터 경계가 U2-L01 참조로만 남아 있다. 빌드가 통과해도 공동 쓰기나 허용하지 않은 방향의 의존성이 추가되었는지 어떤 근거로 판정할지 명확하지 않다.

> R-02 Required action: U2-L01의 원 소유권과 모듈 간 의존 방향, 어댑터 경계를 패키지 또는 모듈 배치와 검증 증거에 대응시켜 확인한다는 인수 기준을 추가한다.

> R-03 Finding: 실제 호환성이 확인된 범위만 고정한다는 원칙은 있다. 후보별 호환 근거와 미확인 또는 실패 결과를 구분해 남기는 기준이 명시되어 있지 않다.

> R-03 Where: requirements.md > NFR11 및 Verification Dependencies

> R-03 Suggested change: U2-L02 후보 고정 표를 연결하여 이번 변경이 사용하는 후보별 버전, 호환 검증 환경·결과, 미고정 사유와 남은 검증을 추적하도록 명시한다.

> R-04 Finding: 반복 종료와 제거의 안전성은 요구하지만, 정상 종료 후 실행 중인 프로세스가 없음을 확인한 경우와 실행 여부 또는 소유권을 확인할 수 없는 경우의 사용자 결과가 구분되지 않는다. 중지를 먼저 수행한 정상 제거 경로의 합격 기준이 모호하다.

> R-04 Required action: 후속 스토리와 설계에 이미 중지된 경우의 재호출 결과 및 제거 허용 조건을 명시한다. 실행 여부나 소유권이 불명인 경우의 보류를 검증하고 두 경로를 각각 시험한다.

> R-05 Finding: 시작 CLI 반환 이후 생존 관측만 요구하므로 즉시 실패하는 프로세스도 관측 시점에 따라 시험을 통과할 수 있다.

> R-05 Suggested change: 사용자 스토리와 호스트 시험에서 일반 사용자로 실행한 현재 설치의 프로세스 시작 성공을 확인할 신호와 시작 직후 실패 대조 조건을 정한다.

**Decision options:**
- **Approve** - continue.
- **Request Changes** - return to the listed artifacts so the required actions can be addressed.

Approve accepts the open review findings R-04 (반복 종료와 제거의 안전성은 요구하지만, 정상 종료 후 실행 중인 프로세스가 없음을 확인한 경우와 실행 여부 또는 소유권을 확인할 수...) and R-05 (시작 CLI 반환 이후 생존 관측만 요구하므로 즉시 실패하는 프로세스도 관측 시점에 따라 시험을 통과할 수 있다) as risk; you can also approve and ask for one to be fixed, or reject one as not applying, saying why.

## Q1. 개정 요구사항을 검토한 뒤 어떻게 진행할까요?

A. Approve — User Stories로 진행합니다. 후속 단계에서 조치할 리뷰 항목이 있으면 함께 적어 주세요.
B. Request Changes — 변경할 기준과 이유를 적어 주세요.

[Answer]: B
