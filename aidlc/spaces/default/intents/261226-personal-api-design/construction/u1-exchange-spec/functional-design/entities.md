# U1 공통 교환 명세 — 논리 모델

단위는 `u1-exchange-spec`이며 도메인 자료의 실소유자가 아닌 명세 소유자다. 기존 `261115-garmin-design`의 [U1 논리 모델](../../../../261115-garmin-design/construction/u1-exchange-spec/functional-design/entities.md)과 [계약 1.0](../../../../261115-garmin-design/inception/contract-design/contract-summary.md)을 기준으로 하며, 아래는 이번 `261226-personal-api-design`의 개정 관리 모델이다. 기존 C05~C08, 승인과 정책의 상세 필드 및 엔티티 소유권은 유지한다. 전송 스키마 원문은 승인된 [계약 요약](../../../inception/contract-design/contract-summary.md)을 따른다.

상위 근거: [unit-of-work](../../../inception/units-generation/unit-of-work.md), [requirements](../../../inception/requirements-analysis/requirements.md), [components](../../../inception/domain-design/components.md).

## Entity Model

```yaml
model_version: "2.0.0-draft"
owner: U1
kind: specification_model
attribute_defaults: {required: true, unique: false, default: none, min: none, max: none}
entities:
  - name: SpecificationRelease
    description: "고정 버전의 공통 명세와 사례 배포 묶음"
    identifier: releaseId
    attributes:
      - {name: releaseId, type: opaque_string, required: true, unique: true}
      - {name: version, type: version_string, required: true, allowed_values: ["1.0.0", "2.0.0-draft"]}
      - {name: registryDigest, type: digest_or_null, required: true, default: null}
      - {name: status, type: enum, required: true, allowed_values: [DRAFT, QUALIFIED, RELEASED]}
    constraints:
      - "배포된 1.0.0은 불변; 2.0은 전체 schema, registry, digest와 소비자 검증 전 DRAFT"
    relationships:
      - {to: ContractDefinition, cardinality: "1 -> 1..*", direction: "release -> definition"}
      - {to: SyntheticFixture, cardinality: "1 -> 0..*", direction: "release -> fixture"}
  - name: ContractDefinition
    description: "공통 계약 버전과 내부 정의의 고정 참조"
    identifier: schemaId
    attributes:
      - {name: schemaId, type: opaque_string, required: true, unique: true}
      - {name: definitionKey, type: enum, required: true, allowed_values: [Common, C01, C02, C03, C04, C05, C06, C07, C08]}
      - {name: schemaDigest, type: digest_or_null, required: true, default: null}
      - {name: sourceAnchor, type: string, required: true}
    constraints:
      - "등록된 버전·fragment만 해석; 임의 원격 스키마 다운로드 금지"
    relationships:
      - {to: SpecificationRelease, cardinality: "1..* -> 1", direction: "definition -> release"}
  - name: SyntheticFixture
    description: "실제 건강자료·비밀을 포함하지 않는 고정 테스트 입력"
    identifier: fixtureId
    attributes:
      - {name: fixtureId, type: opaque_string, required: true, unique: true}
      - {name: releaseRef, type: opaque_string, required: true, references: SpecificationRelease.releaseId}
      - {name: content, type: synthetic_value, required: true}
      - {name: privacyClass, type: enum, required: true, allowed_values: [SYNTHETIC_ONLY]}
    constraints:
      - "동일 릴리스에서 식별자 유일; 실제 사용자·토큰·활동 원문 금지"
    relationships:
      - {to: ConformanceCase, cardinality: "1..* -> 0..*", direction: "fixture -> case"}
  - name: ConformanceCase
    description: "합성 입력과 기대 파싱·구조·의미 결과 및 외부 검증 경계"
    identifier: caseId
    attributes:
      - {name: caseId, type: opaque_string, required: true, unique: true}
      - {name: fixtureRefs, type: list_of_opaque_string, required: true, min: 1, references: SyntheticFixture.fixtureId}
      - {name: expectedResult, type: structured_result, required: true}
      - {name: ruleRefs, type: list_of_rule_id, required: true, min: 1}
    constraints:
      - "예상 결과는 실행 증거 또는 외부 공급자의 영구 보장이 아님"
    relationships:
      - {to: SyntheticFixture, cardinality: "0..* -> 1..*", direction: "case -> fixture"}
  - name: ConformanceAssessment
    description: "실행 여부와 범위가 분명한 적합성 결과"
    identifier: assessmentId
    attributes:
      - {name: assessmentId, type: opaque_string, required: true, unique: true}
      - {name: caseRef, type: opaque_string, required: true, references: ConformanceCase.caseId}
      - {name: state, type: enum, required: true, allowed_values: [PLANNED, MATCHED, MISMATCHED, NOT_RUN]}
      - {name: evidenceRef, type: opaque_string_or_null, required: true, default: null}
    constraints:
      - "MATCHED는 명시된 합성 검사 범위만 의미; 실계정 또는 제품 인수 아님"
    relationships:
      - {to: ConformanceCase, cardinality: "0..* -> 1", direction: "assessment -> case"}
  - name: ConsumerBinding
    description: "각 소비자의 명시적 계약 버전과 적합성 연결"
    identifier: bindingId
    attributes:
      - {name: bindingId, type: opaque_string, required: true, unique: true}
      - {name: consumer, type: enum, required: true, allowed_values: [U2, U3]}
      - {name: releaseRef, type: opaque_string, required: true, references: SpecificationRelease.releaseId}
      - {name: status, type: enum, required: true, allowed_values: [UNASSESSED, CONFORMANT, NONCONFORMANT]}
    constraints:
      - "U2와 U3는 상대 구현 없이 고정 U1 버전과 사례로 각각 평가"
    relationships:
      - {to: SpecificationRelease, cardinality: "0..* -> 1", direction: "binding -> release"}
value_objects:
  - name: Metric
    attributes: [state, quantity, sourceRef, calculationBasis]
    constraints: "7개 상태와 null 조건은 계약의 Common.Metric을 유지"
  - name: Quantity
    attributes: [value, unit]
    constraints: "비음수 십진 문자열과 슬롯별 단위; GTA-NUMERIC-1 적용"
  - name: AnalysisProjection
    attributes: [service, purpose, targetAlias, policyDigest, allowedFieldPaths]
    constraints: "실제 각 경로의 동의와 최신 정책 검증 후 생성"
  - name: AnalysisPeriod
    attributes: [startInclusive, endExclusive, timezone]
    constraints: "시작 포함·끝 제외 및 실제 IANA 시간대"
  - name: SourceRevision
    attributes: [value, provenance, qualification]
    constraints: "C03 필수; 원천 대응과 적격성 미확인이면 실행 종료; 새 원천 보장 주장 금지"
```

`Metric`과 `Quantity`의 값은 U2가 생산하고 U3가 소비한다. U1의 관리 모델은 독립 소유 제품 데이터나 인증정보 저장소가 아니다. `SourceRevision`은 기능 설계상의 판단 개념이며 C03 1.0 전송에 새 필드 구조를 추가하지 않는다.
