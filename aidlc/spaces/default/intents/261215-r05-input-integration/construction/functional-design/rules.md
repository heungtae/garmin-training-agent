# R-05 입력 판정 규칙

## Business Rules

```yaml
rules:
  - id: BR1.1
    statement: 현재 설치 인스턴스를 대상과 대조한다.
    category: validation
    applies_to: ObservedInstallation
    trigger: 입력 시도의 설치 관측
    logic: IF 현재 관측한 설치 식별이 대상과 일치하면 THEN 설치 입력을 통과시킨다.
    violation: 누락, 관측 불가, 불일치 시 보류한다.
    source: [FR1]
  - id: BR1.2
    statement: 보호된 영속 등록 의도의 결속을 확인한다.
    category: authorization
    applies_to: ObservedIntent
    trigger: 입력 시도의 의도 관측
    logic: IF 보호된 저장소의 읽기 경로가 현재 범위와 읽은 의도에 결속한 보호 근거를 확인하고 설치, 구성, 개정, 예약, 목적이 대상과 모두 일치하면 THEN 의도 입력을 통과시킨다.
    violation: 누락, 관측 불가, 보호 근거 부재·불일치, 결속 불일치 시 보류한다.
    source: [FR2]
  - id: BR1.3
    statement: 대상 구성의 현재 유효 확정 개정을 별도로 대조한다.
    category: validation
    applies_to: ObservedRevision
    trigger: 입력 시도의 개정 관측
    logic: IF 확정 상태의 관할 조회 경로가 현재 범위, 구성, 개정에 결속한 확정 근거를 확인하고 개정이 비교 대상 및 보호된 의도의 개정과 일치하면 THEN 개정 조건을 충족한다.
    violation: 누락, 관측 불가, 확정 근거 부재·불일치, 미확정, 다른 구성 또는 개정 불일치 시 보류한다.
    source: [FR3]
  - id: BR1.4
    statement: 같은 시도의 세 관측과 일관성을 모두 확인하고 재시도는 새 관측으로 판정한다.
    category: constraint
    applies_to: InputAttempt
    trigger: 입력 판정 또는 재시도
    logic: IF 각 관측이 현재 호출의 새 범위에 결속되고 세 입력의 비교가 일치하며 관측 시작부터 현재 판정까지 관련 변경이 없음을 신뢰된 경계에서 입증하면 THEN Match를 반환한다.
    violation: 범위 확보 실패는 시도를 생성하기 전에 Hold를 반환한다. 이전 시도 관측, 값 변경, 일관성 증거 부재, 입력 실패는 현재 시도를 보류하고 중단은 결과 없이 종료한다.
    source: [FR3, FR4]
  - id: BR1.5
    statement: 합성 인수 결과와 원본 사례 대응을 기록한다.
    category: policy
    applies_to: 입력 통합 검증
    trigger: 검증 결과 작성
    logic: IF 검증 결과를 기록하면 THEN 원본 사례, 요구사항, 기대·실제 판정, 후속 보류 사유를 함께 연결한다.
    violation: 증거가 없는 항목은 미검증으로 남긴다.
    source: [FR5, NFR1, NFR2]
```

## Rules Summary

| ID | 확인할 사항 |
|---|---|
| BR1.1 | 설치 식별 |
| BR1.2 | 등록 의도의 보호 및 결속 |
| BR1.3 | 확정 개정과 구성 |
| BR1.4 | 동시 유효성, 보류, 재시도 재관측 |
| BR1.5 | 합성 검증 및 후속 경계 |

[승인된 요구사항](../../inception/requirements-analysis/requirements.md)
