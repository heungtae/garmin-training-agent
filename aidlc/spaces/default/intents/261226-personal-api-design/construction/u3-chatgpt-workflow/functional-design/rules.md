# U3 업무 규칙 — Personal API 개정

기준은 [단위 배정](../../../inception/units-generation/unit-of-work-story-map.md), [요구사항](../../../inception/requirements-analysis/requirements.md)과 [교환 계약](../../../inception/contract-design/contract-summary.md)이다. 아래 FR/NFR은 모두 `261226-personal-api-design`에 속한다. 기존 `261115-garmin-design`의 [U3 업무 규칙](../../../../261115-garmin-design/construction/u3-chatgpt-workflow/functional-design/rules.md)은 그대로 유지되며, 같은 번호의 기존 FR은 다른 식별자다.

## Business Rules

```yaml
rules:
  - id: BR1.1
    statement: 개인용 범위와 기존 승인된 워크플로의 영향 추적
    category: constraint
    applies_to: [TrainingGoal, AuthoredPlanVersion, AuthoredPlanInstruction]
    trigger: 워크플로의 기능 또는 정책 개정
    logic: "IF Garmin 개인 API의 반영 범위를 평가하면 THEN 비상업 개인 사용·기존 러닝 계획·명시 승인과 각 문서의 변경 여부를 유지하고 별도 사업 계약을 전제하지 않는다"
    violation: 변경 근거 없이 기존 기능을 삭제하거나 지원을 확정하지 않는다
    source: [FR1]
  - id: BR1.2
    statement: 원천 명세와 실제 소비 증거 구분
    category: validation
    applies_to: [AuthoredPlanVersion]
    trigger: 분석 자료의 표시 또는 소비
    logic: "IF 원천 필드의 존재·단위 또는 계정별 제공이 명세에만 있거나 확인되지 않았다면 THEN 이를 실측 사실로 승격하지 않고 출처와 확인 시점을 설명한다"
    violation: 미확인 값을 측정 사실이나 지원 사실로 표시하지 않는다
    source: [FR2]
  - id: BR1.3
    statement: 종목과 자료 범위 보존
    category: constraint
    applies_to: [TrainingGoal, AuthoredSession, AuthoredPlanVersion]
    trigger: 종목별 분석 또는 계획 작성
    logic: "IF 활동이 러닝 또는 수영이면 THEN 확인한 종목과 실제 이용 범위를 보존하고 러닝 계획은 기존 경계에 따라 작성한다"
    violation: 미지원 종목을 러닝으로 치환하거나 수영 전용 계획을 새로 만들지 않는다
    source: [FR4]
  - id: BR1.4
    statement: 지표 부재와 동의의 분리
    category: authorization
    applies_to: [AuthoredPlanVersion]
    trigger: C03 분석의 읽기 및 응답 생성
    logic: "IF 대상·목적·실제 경로의 C04 동의가 현재 유효하고 지원 계약에 맞으면 THEN 허용된 필드만 사용하고 observed 0, missing, not_collected, estimated, withheld를 구별한다"
    violation: 미허용 값·존재 여부를 노출하거나 부재를 0으로 추정하지 않고 접근 또는 신규 전송을 보류한다
    source: [FR5, NFR1]
  - id: BR1.5
    statement: 불완전 원천과 실패 상태 보존
    category: validation
    applies_to: [AuthoredPlanVersion]
    trigger: C03의 원천 및 전달 완전성 확인
    logic: "IF 원천 종료가 미확인이면 THEN 원천 PARTIAL과 전체 missingPeriods를 보존하고 모든 상세가 도착해도 COMPLETE로 승격하지 않는다"
    violation: 목록 누락·저장 실패를 정상 0건이나 원천 삭제로 판단하지 않는다
    source: [FR6, NFR2]
  - id: BR1.6
    statement: 저장·승인과 독립 처리 상태의 경계
    category: policy
    applies_to: [ApprovalDeclaration, PlanTransferReceipt, AuthoredPlanInstruction]
    trigger: 계획 승인 의사와 Drive 저장 또는 상태 조회
    logic: "IF 사용자가 정확한 버전의 승인 의사를 명시하면 THEN 선언을 보존하고 실제 쓰기·재읽기·권한·신뢰를 별도 확인한다"
    violation: 저장 확인을 독립 승인 증명·U2 수신·평가·Calendar 게시 성공으로 말하지 않는다
    source: [FR7]
  - id: BR1.7
    statement: 증거 수준과 검증 상태 분리
    category: validation
    applies_to: [AuthoredPlanVersion, PlanTransferReceipt]
    trigger: 워크플로 설계와 서비스 적격성 판정
    logic: "IF 합성 사례 또는 명세 문서를 검토했다면 THEN 실제 계정 지원·정책 최신성·독립 승인 신뢰 및 통합 시험과 다른 증거로 기록한다"
    violation: 미실행 시험과 실제 연결을 성공으로 표시하지 않는다
    source: [FR8, NFR3]
```

## 규칙 요약

| 규칙 | 책임 | 흐름 |
|---|---|---|
| BR1.1–1.3 | 개인 사용·원천 근거·종목 경계 | 요청·자료 확인 |
| BR1.4–1.5 | 대상별 동의, 지표 부재와 부분 수집 | 자료 검사·분석 |
| BR1.6 | 작성·승인 선언·실제 저장·독립 결과 구분 | 계획 및 전달 |
| BR1.7 | 합성·명세·실환경 증거 분리 | 전 흐름 검증 |
