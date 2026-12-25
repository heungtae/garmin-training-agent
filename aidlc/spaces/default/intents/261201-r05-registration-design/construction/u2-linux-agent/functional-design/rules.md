# R-05 규칙

```yaml
rules:
  - id: BR1.1
    statement: 완전한 관측과 유효한 입력을 확인한 등록만 소유 근거를 발행한다.
    category: validation
    applies_to: ScheduleRegistration
    trigger: "#15 등록 및 재시도"
    logic: IF 같은 등록 시도의 설치·확정 개정·보호된 의도·실제 단위 쌍과 상태가 발행 확정 시점까지 일치함을 입증하면 THEN 완료 근거를 공개한다.
    violation: 발행 없이 보류하고 실제 상태를 재관측한다.
    source: FR1
  - id: BR2.1
    statement: 확인된 제거 요청에서 선택을 도출하고 전체 소유를 대조한다.
    category: authorization
    applies_to: MaintenanceRequest
    trigger: "#11 UNINSTALL 사전 검증"
    logic: IF 현재 영향 범위가 confirmedImpact와 같고 선택 전체의 소유가 재검증되면 THEN 확인된 대상의 변경만 허용한다.
    violation: 이벤트나 호스트 변경 없이 보류하고 각 선택의 판정과 전체 사유를 해당 요청에 연결한다.
    source: FR2
  - id: BR3.1
    statement: 신규 예약 시작만 중단하고 진행 작업과 데이터를 보존한다.
    category: policy
    applies_to: ScheduleRegistration
    trigger: 선택 전체의 제거 사전 검증 성공
    logic: IF 사전 검증이 여전히 유효하면 THEN 선택한 예약의 신규 및 대기 기동 차단과 경계 전에 시작한 실행 보존을 별도로 관측한다.
    violation: 중단이 미확인인 경우 성공으로 집계하지 않는다. 이미 시작된 작업 및 자료는 보존한다.
    source: FR3
  - id: BR4.1
    statement: 합성 사례와 실제 인수 증거를 구분한다.
    category: constraint
    applies_to: R-05 설계 및 검증 기록
    trigger: 설계 검토 또는 재개 검토
    logic: IF 실제 발행 근거와 독립 검토 및 Ubuntu 관리자 증거가 충족되면 THEN 포트폴리오가 재개를 판단할 수 있다.
    violation: 검증 미충족을 기록하고 차단 상태를 유지한다.
    source: FR4
```

| ID | 기준 |
|---|---|
| BR1.1 | 완전한 등록 관측 이후 확정 |
| BR2.1 | 승인 범위와 선택 전체의 소유 검증 |
| BR3.1 | 신규 예약 시작 중단 및 보존 확인 |
| BR4.1 | 설계 증거와 실제 인수 증거 구분 |

NFR1은 민감정보를 제외한 한국어 판정으로, NFR2는 중단 발행·재시도·재검증 및 관측 실패 규칙으로 적용한다.
