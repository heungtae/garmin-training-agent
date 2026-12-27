# U2 Linux 에이전트 — 업무 규칙

아래 BR의 FR은 모두 `261226-personal-api-design`의 [requirements](../../../inception/requirements-analysis/requirements.md)이며, 기존 intent의 동명 FR과 구분한다. 기존 [U2 업무 규칙](../../../../261115-garmin-design/construction/u2-linux-agent/functional-design/rules.md) 중 승인·안전·정책·일정 게시 규칙을 유지하며 다음은 Personal API 개정이다.

## Business Rules

```yaml
rules:
  - id: BR1.1
    statement: 개인용 경계를 준수하고 기존 기능 영향을 추적한다
    category: policy
    applies_to: [SourceQuery, PolicyGrant]
    trigger: 실행 설정 또는 설계 개정
    logic: 'IF 개인 계정과 목적이 확인되지 않으면 THEN 외부 조회·전송을 보류한다'
    violation: 사용자에게 설정과 제한을 표시하고 이전 유효본을 보존
    source: FR1
  - id: BR1.2
    statement: 공급자 명세·관측·미확인을 구분하고 변경 영향을 평가한다
    category: validation
    applies_to: [SourceQuery, CollectionRun]
    trigger: 공식 명세 비교 또는 응답 구조 변경
    logic: 'IF 명세 또는 필드가 변경되면 THEN 출처와 확인 시점을 기록하고 영향·회귀·필요한 계약 변경을 검토한다'
    violation: 관련 검증되지 않은 변환과 신규 게시를 보류
    source: FR2
  - id: BR1.3
    statement: 개인 키로 토큰을 얻고 인증 실패를 구분한다
    category: authorization
    applies_to: [SourceQuery, CollectionRun]
    trigger: 원천 요청과 토큰 만료
    logic: 'IF 키나 토큰이 부재·거절·만료되면 THEN 인증 오류를 표시하고 자료 없음을 주장하지 않는다'
    violation: 안전한 종료와 재인증 안내, 비밀과 응답 원문을 로그에서 제외
    source: FR3
  - id: BR1.4
    statement: 러닝과 수영을 구분해 기간 경계를 검증한다
    category: validation
    applies_to: [SourceQuery, ActivityObservation]
    trigger: 활동 유형·목록·상세 조회
    logic: 'IF 유형이 러닝·수영이 아니거나 모호하면 THEN 러닝으로 치환하지 않고 제외 또는 미상으로 보존한다'
    violation: 유효 범위 밖 수치의 집계를 거부하고 누락 또는 미상 상태를 유지
    source: FR4
  - id: BR1.5
    statement: 관측 지표의 값·부재·단위·공유 상태를 분리한다
    category: calculation
    applies_to: [MetricObservation, PolicyGrant]
    trigger: 값 변환·분석 투영
    logic: 'IF 값 또는 단위가 없으면 THEN missing으로 처리하고 실제 0은 observed로 보존한다; 미허용은 withheld다'
    violation: 추정 단위와 비동의 필드를 외부로 전송하지 않음
    source: FR5
  - id: BR1.6
    statement: 원천 종결과 수정·삭제의 보장을 가정하지 않는다
    category: constraint
    applies_to: [CollectionRun, ActivityObservation]
    trigger: 페이지 종료·중복·순서 변화 또는 sourceRevision 확인
    logic: 'IF 빈 페이지의 원천 완전성을 입증할 수 없으면 THEN PARTIAL과 전체 기간 missingPeriods를 표현한다; IF 유효 sourceRevision을 확인·연결할 수 없으면 THEN 오류를 표시하고 실행을 종료한다'
    violation: 해당 실행의 신규 게시·후속 자동 처리를 중단하고 이전 유효본을 보존
    source: FR6
  - id: BR1.7
    statement: 로컬·Drive·GitHub의 저장 결과를 독립 보존한다
    category: policy
    applies_to: [PublicationAttempt, PolicyGrant]
    trigger: 분석 게시·원격 응답·재개
    logic: 'IF 대상이 실패·충돌·결과 미확인이면 THEN 해당 대상 상태와 이전 유효본을 보존하고 다른 대상의 성공을 취소하지 않는다'
    violation: 미확인 쓰기를 성공으로 선언하거나 무조건 재생성하지 않음
    source: FR7
  - id: BR1.8
    statement: 설계·합성·실환경 검증 증거를 분리한다
    category: validation
    applies_to: [CollectionRun, PublicationAttempt]
    trigger: 시험 계획·인수 판정·API 갱신
    logic: 'IF 검증이 합성 또는 부분 실조회라면 THEN 완전 동기화나 실제 전체 연동을 통과한 것으로 표시하지 않는다'
    violation: 시험 조건과 미실행 사유를 유지하고 해당 기능의 적격성 판정을 보류
    source: FR8
```

## 규칙 요약

BR1.1~BR1.8은 각각 이번 intent의 FR1~FR8에 연결된다. 기존 U2 승인·개정·평가·Calendar의 규칙과 사용자 동의를 완화하지 않는다. 2.0 초안은 U1의 전체 스키마·동의·호환 시험이 준비되기 전 활성화하지 않는다.
