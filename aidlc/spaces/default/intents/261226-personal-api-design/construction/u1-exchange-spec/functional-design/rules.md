# U1 공통 교환 명세 — 업무 규칙

source의 FR/NFR은 이 intent `261226-personal-api-design`의 식별자다. 기존 intent `261115-garmin-design`의 [기존 U1 규칙](../../../../261115-garmin-design/construction/u1-exchange-spec/functional-design/rules.md)은 보존하며 번호를 이 문서의 요구사항 번호와 혼동하지 않는다. 아래 규칙은 U1의 명세 부분이고 실제 조회·게시·워크플로 수행은 U2/U3 책임이다.

## Business Rules

```yaml
rule_set: U1-PERSONAL-API-DESIGN
rules:
  - id: BR1.1
    statement: "개인용 계약과 기존 설계의 변경 영향을 추적한다."
    category: constraint
    applies_to: [SpecificationRelease, ContractDefinition]
    trigger: "명세 개정 또는 검증 계획 수립"
    logic: "IF 기존 결정 또는 문서가 새 명세와 관련되면 THEN 해당 문서의 수정·유지·후속과 출처를 기록한다. 별도 사업 계약을 가정하지 않되 공식 이용 약관을 구분한다."
    violation: "출처 또는 개정 영향 미확인이면 배포 적격성을 보류한다."
    source: [FR1, NFR3]
  - id: BR1.2
    statement: "공식 원천 관찰과 내부 교환 계약을 구별한다."
    category: validation
    applies_to: [ContractDefinition, Metric, Quantity]
    trigger: "Garmin 필드의 타입·단위·선택성 대응"
    logic: "IF 공식 명세와 실조회가 서로 다른 범위를 보여주면 THEN 출처·확인 시점·미확인을 각각 기록한다. Swagger에 없는 필수성·단위·변경 보장을 만들지 않는다."
    violation: "근거 없는 필드를 보류하고 미확인으로 표시한다."
    source: [FR2, NFR3]
  - id: BR1.3
    statement: "러닝과 수영 유형 및 조회 불확실성을 보존한다."
    category: constraint
    applies_to: [AnalysisPeriod, Metric, C03]
    trigger: "종목·기간과 수집 상태의 교환"
    logic: "IF 종목은 running 또는 swimming THEN 해당 종목을 보존한다. 내부 기간은 시작 포함 끝 제외이며 목록 API의 현지 시작일 양끝 포함 변환은 U2에서 대조한다. 다른 종목을 running으로 치환하지 않는다."
    violation: "알 수 없는 유형과 기간은 임의 확정하지 않고 오류 또는 미확인으로 둔다."
    source: [FR4]
  - id: BR1.4
    statement: "지표 상태·단위·서비스별 동의를 구분한다."
    category: authorization
    applies_to: [Metric, Quantity, AnalysisProjection, C03, C04]
    trigger: "지표의 생산·투영·수신"
    logic: "IF 2.0 검증과 대상 경로별 grant가 모두 적격 THEN 슬롯별 승인 단위와 observed/computed/estimated/missing/not_collected/not_applicable을 유지한다. IF 미허용 THEN withheld와 세 null만 보낸다. 실측 0은 observed 0이고 불명확한 poolLength 단위는 missing이다."
    violation: "잘못된 단위·음수·미승인 원천 노출·추가 필드를 거절하고 개인정보를 기록하지 않는다."
    source: [FR5, NFR1]
  - id: BR1.5
    statement: "원천 미확인 종료와 필수 리비전 오류를 구분한다."
    category: policy
    applies_to: [SourceRevision, AnalysisPeriod, C03]
    trigger: "원천 조회 종료 또는 분석 스냅샷 준비"
    logic: "IF 필수 sourceRevision의 안전한 원천 대응을 확인하지 못하면 THEN 오류를 표시하고 해당 실행을 종료하며 새 스냅샷과 후속 자동 처리를 중단한다. ELSE IF 빈 페이지를 관찰했으나 원천 완전성이 미확인이면 THEN PARTIAL과 전체 period의 missingPeriods를 표현한다."
    violation: "기존 유효본 보존; 성공·삭제·완전성을 추정하지 않는다."
    source: [FR6, NFR2]
  - id: BR1.6
    statement: "고정 계약과 저장 대상별 정책을 독립적으로 적용한다."
    category: authorization
    applies_to: [SpecificationRelease, ConsumerBinding, AnalysisProjection, C03, C04]
    trigger: "계약 버전 선택 및 외부 저장·소비"
    logic: "IF 신뢰된 고정 registry와 같은 버전의 계약·digest·정책 및 각 경로의 동의가 적격 THEN 그 계약의 자료만 교환한다. 1.0 내용은 불변이고 2.0은 배포와 소비자 검증 전 초안이다. 결과·부분 실패·미확인을 분리한다."
    violation: "알 수 없는 버전·권한·정책 최신성은 보류하며 이전 유효본을 덮어쓰지 않는다."
    source: [FR7, NFR1, NFR2]
  - id: BR1.7
    statement: "합성 사례와 실환경 근거를 분리해 검증한다."
    category: validation
    applies_to: [ConformanceCase, ConformanceAssessment, ConsumerBinding]
    trigger: "적합성 평가 또는 설계 검증 계획 개정"
    logic: "IF 합성 기대값과 실제 결과가 일치하면 THEN 수행한 합성 범위만 일치로 기록한다. 공식 문서 대조, 사용자 승인된 최소 실조회, Drive/GitHub 실환경과 전체 통합 인수는 별도 근거로 남긴다."
    violation: "미실행 시험을 통과로 주장하거나 합성 결과를 실서비스 적격성으로 승격하지 않는다."
    source: [FR8, NFR3]
```

## 규칙 요약

| 규칙 | 핵심 |
|---|---|
| BR1.1~BR1.3 | 개인용 범위, 공식 관찰·종목·기간의 구분 |
| BR1.4 | 값·부재·단위·대상별 동의 |
| BR1.5 | 필수 리비전 미확인 시 오류 종료, 그 외 미확인 원천 종료의 PARTIAL |
| BR1.6~BR1.7 | 버전·저장 경계와 합성/실환경 검증의 분리 |
