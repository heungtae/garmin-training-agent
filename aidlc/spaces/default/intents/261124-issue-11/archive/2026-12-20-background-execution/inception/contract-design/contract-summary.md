# #11 계약 요약

[U2 작업 단위](../units-generation/unit-of-work.md)와 [의존성](../units-generation/unit-of-work-dependency.md)은 병합된 #8을 선행으로 삼는다. [도메인 구성](../domain-design/components.md)과 [요구사항](../requirements-analysis/requirements.md)에 따라 L01의 모듈 및 어댑터 경계와 설치 수명주기에 기존 계약을 적용한다.

## Contracts

| # | Provider Unit | Consumer | Mechanism | Owner |
|---|---|---|---|---|
| C01 및 U1 고정 규범 | U1 · 교환 명세 | U2 · 명세를 사용하는 소유 모듈 | 버전 고정 JSON Schema와 규범 | U1 · 스키마 및 규범 |
| 승인된 U2 소비·생산 경계 | 자료 및 결과의 원 소유자 | 해당 U2 소비 모듈 또는 승인된 교환 상대 | 승인 계약에 정의된 자료 교환 | 승인 계약에 등록된 원 소유자 |

## Per-contract Specification

아래 참조는 병합된 기준 `1d0205c8b408a1ea298a19465e70320d87885157`에서 사용한다. 정의의 원문은 각 등록 스키마와 승인 계약 문서에 있다.

```shared-schema
provider: U1
consumer: U2
registry: spec/u1/registry.json
consumer_registry: spec/u1/u2-owned-registry.json
canonicalization_schema: spec/u1/C01.schema.json
compatibility_check: tests/u1/check_preserved_contracts.py
```

- 형식과 버전은 [고정 레지스트리](../../../../../../spec/u1/registry.json)의 등록 경로와 버전을 따른다. [C01](../../../../../../spec/u1/C01.schema.json), 공통 규범 및 [U2 소유 레지스트리](../../../../../../spec/u1/u2-owned-registry.json)의 경계는 [승인 계약 요약](../../../261115-garmin-design/inception/contract-design/contract-summary.md)에 연결된다.
- U2가 형식 검사를 소비하는 방식과 오류, 제한, 재시도는 승인 계약에서 정한 범위로 유지한다. L01에서는 외부 전송 및 예약 업무 실행의 실제 적격성을 전제로 삼지 않는다.
- 계약 보존은 [회귀 검사](../../../../../../tests/u1/check_preserved_contracts.py)와 [#8의 시험 결과](../../../261122-issue-8/construction/build-and-test/test-results.md)를 기준으로 검증한다. 이번 단계의 비교에서 병합 기준과 현재 워크트리 사이의 `spec/u1` 및 `tests/u1` 차이는 없었다. 회귀 시험 실행은 후속 검증 근거로 남긴다.

## Contract Ownership Rules

U1은 고정 규범과 배포 스키마를, U2의 각 모듈은 명시된 자료 및 효과를 소유한다. 설치·제거 CLI는 OperationControl 경계에서 처리한다. 새 공유 형식과 호환성 변경은 이번 이슈 범위에 없다. 변경 제안이 생기면 적용 전에 감독자에게 보고한다. 추가 필드 처리도 임의로 완화하지 않고 등록된 스키마를 따른다.

## Open Questions

| Contract | Question | Blocks |
|---|---|---|
| 해당 없음 | 승인 원문과 병합 명세를 적용한다. | 해당 없음 |
