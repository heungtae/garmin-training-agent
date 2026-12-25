# 등록 입력 판정 규칙

```yaml
rules:
  - id: BR1.1
    statement: "해당 시도의 #12 의도와 #14 확정 개정을 대조한다"
    category: validation
    applies_to: "#15 등록 시도"
    trigger: "등록 근거 준비"
    logic: "IF 보호된 영속 의도가 설치·구성·확정 개정·예약·목적에 결속되고 #14의 유효 확정 개정과 일치하면 THEN 실제 단위를 대조한다"
    violation: "누락, 불일치, 미확정 또는 관측 불가 시 완료 근거 비공개"
    source: [FR1, FR2]
  - id: BR1.2
    statement: "일관성이 입증된 경우에만 근거 확정을 허용한다"
    category: constraint
    applies_to: "#15 완료 근거"
    trigger: "기록 확정"
    logic: "IF 독립 관측한 설치 인스턴스가 대상과 일치하고 실제 단위 쌍이 보호된 의도와 확정 개정의 기대값에 일치하며 네 근거의 일치가 마지막 대조부터 기록 확정까지 보호되면 THEN 완료 근거 공개 가능"
    violation: "변경, 보호 입증 불가, 관측 실패 또는 중단 시 해당 시도의 완료 근거 비공개. 재시도는 네 근거 재관측"
    source: [FR3]
  - id: BR1.3
    statement: "합성 증거와 실제 인수 상태를 기록한다"
    category: policy
    applies_to: "검증 산출물"
    trigger: "합성 결과 기록"
    logic: "IF 사례를 기록하면 THEN 합성 값·예상 판정·추적 ID를 보고하고 실제 통합 검증 상태를 별도로 표시한다"
    violation: "누락 시 해당 사례 미검증"
    source: [FR4, NFR1, NFR2]
```

| 규칙 | 책임 |
|---|---|
| BR1.1 | #12·#14 입력 일치 |
| BR1.2 | #15 발행 경계와 재시도 |
| BR1.3 | 검증 결과와 통합 상태 기록 |
