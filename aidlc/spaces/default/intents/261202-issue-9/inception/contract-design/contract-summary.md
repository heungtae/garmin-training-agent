# #9 S02 교환 계약 대조

## 기준과 입력

[승인된 단위 정의](../../../261115-garmin-design/inception/units-generation/unit-of-work.md)와 [의존성](../../../261115-garmin-design/inception/units-generation/unit-of-work-dependency.md)의 기존 U1/U2/U3 경계를 승인된 계획에 따라 재사용한다. U1은 명세와 합성 판정 사례를 소유하고 U2·U3는 이를 독립 소비한다. U1의 자체 검증에는 U2·U3 구현이나 외부 서비스가 필요하지 않다. 이 변경은 [승인된 #9 요구사항](../requirements-analysis/requirements.md)의 로컬 검증 범위에 한정한다.

wire 형식과 의미의 규범은 [승인 계약 원본](../../../261115-garmin-design/inception/contract-design/contract-summary.md), [U1 기능 설계](../../../261115-garmin-design/construction/u1-exchange-spec/functional-design/functional-spec.md), #8 병합 개정 `1d0205c8`의 `spec/u1/`과 레지스트리다. 여기서는 원본을 참조해 중복 스키마 정의를 피한다.

## 계약 목록

| # | 제공 | 소비 | 방식과 책임 |
|---|---|---|---|
| C01 | U1 | U2 | 고정 버전 명세와 합성 사례 |
| C02 | U1 | U3 | C01과 같은 버전의 명세와 합성 사례 |
| C03 | U2 | U3 및 허용된 외부 연결 도구 | 분석 root와 Detail, U2 생산 및 U1 명세 |
| C04 | U2 | U2 전송 모듈·U3 | 검증 가능한 정책 표현, U2 원 정책 소유 |
| C05 | U3 | U2 | 목표·계획 작성본, U2 수신 및 검증 |
| C06 | U3 | U2 | 승인 선언과 근거 위치, U2 독립 승인 판정 |
| C07 | U3 | U2 | 폐기·교체·게시 취소 요청, 처리 책임은 대상 소유자 |
| C08 | U2·U3 결과 소유자 | 허용된 U2·U3와 사용자 | 독립 처리 결과, 상태별 생산자가 사실에 책임 |

```yaml
shared-schema:
  common_registry: spec/u1/registry.json
  common_version: 1.0.0
  common_ids: [C01, C02, C03, C04, C05, C06, C07, C08]
  detail_ref: "urn:gta:contract:C03:1.0.0#/$defs/Detail"
  u2_owned_registry: spec/u1/u2-owned-registry.json
  u2_owned_ids: [EVALUATION, LLM_REQUEST, LLM_RESPONSE]
  normative_spec: 261115-garmin-design/inception/contract-design/contract-summary.md
```

## 검증 경계

- WF2의 신뢰된 대상과 유한 한도를 적용한다. UTF-8 JSON 객체 하나를 엄격히 파싱하고 승인된 스키마를 대조한다. 문서 전체 RFC 8785 JCS SHA-256을 사용한다. C06의 선언이나 부분 해시는 이전 승인 재사용의 근거가 될 수 없다.
- 구조 적합과 의미 적합을 각각 판정한다. GTA-NUMERIC-1의 정확 합계 30+18자리, 정확 유리수 중간 256자리, 파생 6자리 HALF_EVEN, 정규형 오차 0 및 계산 근거는 원 계약의 수치 표와 NUM-01~16으로 대조한다.
- WF3의 공유 투영, root/Detail 계보, 개수·ID 유일성, UTC 순간 및 activityId 코드 포인트 정렬, 요약/상세 일관성을 검증한다. FD13~15의 DATA_INVALID, SOURCE_INCOMPLETE/PARTIAL, EMPTY 및 NEVER_COLLECTED를 구분한다. FD23과 FD02의 버전·내용 불일치에서는 승인 설계의 보류 판정과 이전 유효본 보존을 적용한다.
- WF4에서는 신뢰된 전송 설정과 실제 소비 연결로 활성 `ANALYSIS` 경로를 정한다. 수신 C03이 최종 독자를 생략해도 저장소와 독자의 각 `(service, purpose, targetAlias)`에 해당하는 유일한 C04 grant를 확인한다. 각 grant에서 승인 계약에 정의된 분석용 9개 필드만 추려 ASCII 순으로 정렬한 집합이 `projection.allowedFieldPaths`와 정확히 같아야 한다. 저장소의 집합만 일치하고 독자 grant가 누락되거나 독자의 분석용 집합이 다르면 `PERMISSION_DENIED`로 전체 신규 전송을 보류한다. 두 경로의 분석용 집합이 정확히 일치하고 C04 grant 한쪽에 `plan.sessions` 같은 비분석 키도 포함된 합성 대조 사례는 이 집합 검사를 통과하며, 해당 비분석 키는 C03 투영에 포함되지 않는다.
- WF5에서는 구조에 맞는 C05라도 세션 ID·세션 버전의 유일성, 날짜·주차·적용 기간 또는 개정 계보 조건을 위반하면 계획 전체를 보류한다. C06 승인 선언은 전체 C05 JCS SHA-256 digest, 현재 C04 `policyDigest`, 해당 사용자 및 정확한 `PUBLISH_PLAN` 행위에 결합해 대조한다. 선언 구조가 적합해도 독립 승인 검증을 거친 것으로 표시하지 않는다.
- WF6의 정확한 미래 관리 대상, 계보 및 변경 내용에 결합된 승인 버전을 검증한다. 실제 외부 게시·취소·원격 복구는 소비자 검증으로 남는다.

## 소유권 및 호환성

고정 버전 ID, 스키마 및 두 레지스트리의 소유권을 보존한다. 스키마가 허용하는 확장만 적용하고 승인 대상 문서의 전체 내용을 digest에 포함한다. 호환성 판단은 #8 기준 파일 보존과 기존 테스트, 신규 의미 회귀 결과를 근거로 한다. 계약 변경 제안은 현재 없다.

## 미해소 적격성

| 계약 | 증거가 필요한 항목 | 영향 |
|---|---|---|
| C04 / OPEN-010 | 원 정책의 최신성 및 철회에 대한 실제 확인 | 검증 불가 신규 외부 전송 보류 |
| C06·C07 / OPEN-006 | 적격 승인 발급·검증과 실제 연동 | 자동 게시·변경·취소 보류 |
| C01·C02·P01 / OPEN-004~005 및 C08 | 실제 도구 권한과 저장·읽기 결과 확인 | 실제 저장·상태 안내 자격 미검증 |
| 공통 한도·계산·시간대 | 실제 입력 한도, 도구 및 적격 tzdb | 확인되지 않은 프로필의 사용을 보류 |

#9는 합성 검증과 기존 계약 회귀 증거를 제공한다. 외부 연동 적격성은 해당 소비자 결과에 근거해 판단한다.
