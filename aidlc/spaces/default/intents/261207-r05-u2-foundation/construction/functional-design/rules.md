# 기반 검증 규칙

```yaml
rules:
  - id: BR1.1
    statement: U2 단일 라이브러리 기반을 구성한다.
    category: constraint
    applies_to: 워크스페이스
    trigger: 추출 검증
    logic: IF Cargo 메타데이터를 조회하면 THEN 승인 범위의 단일 라이브러리 멤버만 반환한다.
    violation: 추출 검증 실패
    source: FR1
  - id: BR2.1
    statement: 두 식별 값이 존재하고 모든 구성 값이 같을 때만 동일 설치 파일로 판정한다.
    category: validation
    applies_to: InstallationIdentity
    trigger: 식별 대조
    logic: IF 두 식별 값이 존재하고 동일하면 THEN 일치로 판정한다.
    violation: 불일치 또는 미확인
    source: FR2
  - id: BR3.1
    statement: 동일 요청과 동일 대상 범위의 제거 확인만 인정한다.
    category: validation
    applies_to: MaintenanceRequest
    trigger: 확인 검증
    logic: IF 요청 ID가 일치하고 목적이 UNINSTALL이며 양쪽의 원본 WorkRef 집합이 같고 비어 있지 않고 모든 원본 참조가 별도 검사에서 해석되면 THEN 확인으로 분류한다.
    violation: 미확인 및 사유 반환. 양쪽이 비어 있으면 빈 대상 범위이며 다른 원본 참조가 같은 대상으로 해석되면 집합 불일치이다.
    source: FR3
  - id: BR3.2
    statement: 대응 근거가 없는 기존 확인은 미확인으로 기록한다.
    category: policy
    applies_to: ConfirmedImpact
    trigger: 기존 입력 평가
    logic: IF 기존 표현에서 요청 ID와 목적 및 대상 범위를 입증할 수 없으면 THEN 미확인으로 기록한다.
    violation: 통합 전달 기록에 부족한 필드와 사유 기재
    source: FR3
```

| 규칙 | 판정 |
|---|---|
| BR1.1 | 단일 라이브러리 구성 |
| BR2.1 | 설치 파일 식별 값의 동일성 |
| BR3.1 | 동일 요청과 정확한 대상 범위 확인 |
| BR3.2 | 대응 근거가 부족한 기존 입력을 미확인으로 유지 |
