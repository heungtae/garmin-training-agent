# U1 공통 교환 명세 — 기능 설계

U1은 U2/U3가 참조하는 공통 명세·버전·합성 사례를 관리하며 제품 기능을 대신 실행하지 않는다. [기존 U1 기능 설계](../../../../261115-garmin-design/construction/u1-exchange-spec/functional-design/functional-spec.md)의 WF1~WF7, 승인·계획·안전 및 C01~C08의 1.0 규칙을 유지하고 다음 변경을 적용한다. 상류의 동일 FR/NFR 번호는 intent별로 다르므로 이 문서의 FR1~FR8은 `261226-personal-api-design`을 가리킨다. [논리 모델](entities.md), [규칙](rules.md), [개정 계약](../../../inception/contract-design/contract-summary.md)이 기준이다.

## WF1 — 계약 선택과 변경 영향

1. U1은 1.0의 고정 registry·계약 digest·기존 합성 사례를 유지한다. 배포된 동일 버전의 바이트를 변경하지 않는다.
2. 2.0 초안의 일곱 종목 지표와 C04 grant 변경은 새 버전으로 관리한다. 전체 JSON Schema, registry, digest와 U2/U3 적합성 시험을 완료하기 전 배포하지 않는다.
3. 원천 Swagger 관찰과 자체 계약 요구를 구별한다. Garmin의 현재 API 구조가 변경되면 U2가 원천을 재확인하고 U1은 공유 계약 영향과 필요한 호환성 사례를 확인한다. 감지 주기·전체 문서 취합 책임은 상류에서 미해결이다.

## WF2 — 지표와 동의 투영

U2는 승인된 현행 계약과 각 실제 경로의 C04 정책·목적·동의가 유효한지 확인하고, 값이 허용되지 않은 고정 슬롯을 `withheld` 및 세 null로 투영한다. 2.0 초안의 `runCadence`는 steps/min, `swimCadence`는 strokes/min, `poolLength`는 m, `activeLengths`·`totalStrokes`는 count, `averageStrokesPerLength`는 strokes/length, `averageSwolf`는 자체 라벨 swolf-score다. 각 슬롯별 grant를 따로 요구한다. `poolLength`는 원천 `unitKey=meter`일 때만 변환하며 그 외 미확인 단위는 missing이다. 러닝/수영에 해당하지 않는 슬롯은 not_applicable이다. U3는 고정된 같은 버전과 정책을 검사한 후 허용된 결과만 소비한다.

관측된 0, 부재·null, 미수집, 해당 없음, 비공개, 계산 및 추정을 구별한다. 심박·거리·시간·속도 등 기존 C03 슬롯의 기존 단위/동의 및 `GTA-NUMERIC-1`을 보존한다. 알 수 없는 필수 필드, 잘못된 단위와 허용되지 않은 정보는 거절한다. 1.0 수신자의 2.0 지원 부재와 1.0 신규 투영 조건에 관한 R-06은 사용자가 R-04를 근거로 적용 제외했다. 승인된 계약 문구의 잠재적 해석 차이를 해결되었다고 주장하지 않으며 추후 해당 실행이 가능해지면 검토가 필요하다.

## WF3 — 원천 리비전·완전성·오류

1. U2가 C03 필수 `sourceRevision`의 안전한 원천 대응을 확인하지 못하면 오류를 표시하고 해당 수집·분석 실행과 신규 게시·후속 자동 처리를 종료한다. 이전 유효본은 보존한다. Swagger `metadataDTO.lastUpdateDate`의 존재는 유일 리비전이나 수정/삭제 보장을 뜻하지 않는다. 현재 그 대응 적격성은 미확인이다.
2. 리비전 등 모든 게시 전제가 충족된 경우라도 원천 목록 종료가 미확인이면 결과는 PARTIAL, `missingPeriods`는 전체 `period`로 표현한다. 관측된 유효 운동은 보존하고 사용자는 전체 누락 가능성을 알 수 있다. U3는 전체 파일을 수신해도 COMPLETE로 승격하지 않는다.
3. U2의 오류 및 저장 대상별 부분 실패를 C08의 실제 확인 가능한 결과로 구분한다. U1의 합성 사례는 별도 권한과 실제 원격 성공을 증명하지 않는다.

## 상태 전이

| 대상 | 현재 상태와 조건 | 다음 상태·의미 |
|---|---|---|
| 2.0 명세 | DRAFT, 스키마·사례·소비자 검증 미완료 | DRAFT 유지; 적격성 확인 전 배포 금지 |
| 자료 수집 | 리비전 원천 대응 미확인 | 오류 표시·해당 실행 종료; 이전 유효본 유지 |
| 자료 수집 | 리비전 적격, 원천 종료 미확인 | PARTIAL과 전체 기간 누락; 관측 자료는 보존 |
| 소비자 수신 | 버전·정책 또는 동의 미확인 | 신규 전달 보류; 성공을 추정하지 않음 |
| 합성 검증 | PLANNED 또는 NOT_RUN | 실제 수행된 범위만 MATCHED/MISMATCHED로 기록 |

## 합성 적합성 및 검증 계획

| ID | 조건·입력 | 기대 결과 | 증거·상태 |
|---|---|---|---|
| U1-P01 | running 값 170 steps/min, 2.0 grant 허용 | observed 170; U3가 동일 버전으로 소비 | 합성 설계, 미실행 |
| U1-P02 | 같은 값, 해당 grant 없음 | withheld와 세 null; 값 존재 추론 불가 | 합성 설계, 미실행 |
| U1-P03 | 수영 길이 수 0, null, 미수집 | observed 0, missing, not_collected 각각 구별 | 합성 설계, 미실행 |
| U1-P04 | poolLength 단위 미확인 또는 잘못된 지표 단위 | missing 또는 유효성 거절, 단위 추정 금지 | 합성 설계, 미실행 |
| U1-P05 | 리비전 없음 또는 후보의 적격성 미확인 | 오류 표시, 실행 종료, 새 게시 없음, 이전 유효본 보존 | 합성 설계, 미실행 |
| U1-P06 | 리비전 적격을 전제로 빈 페이지 및 완전성 미확인 | PARTIAL·전체 기간 missingPeriods, U3 COMPLETE 승격 금지 | 합성 설계, 미실행 |
| U1-P07 | 1.0 소비자에 2.0 문서 또는 미등록 schema | 수신 거절; 버전 전환 정책의 승인된 범위 별도 확인 | 합성 설계, 미실행 |
| U1-P08 | 공식 Swagger·승인된 최소 실조회·Drive/GitHub 실제 결과 | 각 출처·환경·시점과 증거 수준 별도 기록 | 기존 제한적 Garmin 조회는 관측됨; 이 설계 및 저장 실환경은 미검증 |

## Entity Relationship Diagram — 파생 뷰

```mermaid
erDiagram
    SpecificationRelease ||--|{ ContractDefinition : contains
    SpecificationRelease ||--o{ SyntheticFixture : provides
    ConformanceCase }o--|{ SyntheticFixture : uses
    ConformanceCase ||--o{ ConformanceAssessment : assessed
    SpecificationRelease ||--o{ ConsumerBinding : binds
```

텍스트 대체: 명세 배포는 여러 계약 정의와 합성 입력을 연결한다. 적합성 사례는 입력과 평가를 연결하고 소비자는 특정 명세 버전에 결합된다. 도메인 엔티티의 원 소유는 U2/U3에 남는다.

## Rules Summary — 파생 뷰

| 규칙 | 담당 |
|---|---|
| BR1.1·BR1.2 | 개인용 범위와 공식 관찰·출처 추적 |
| BR1.3·BR1.4 | 종목·기간·지표·동의 표현 |
| BR1.5 | 리비전 오류 종료와 불완전성 표시 |
| BR1.6·BR1.7 | 버전 및 저장 경계와 증거 구분 |

## 미해결과 인계

- U1은 2.0 전체 JSON Schema와 합성 fixture, registry/digest를 아직 발행하지 않았다. U2/U3 상세 설계와 독립 소비자 시험의 입력으로 넘긴다.
- 필수 sourceRevision의 적격 대응이 현재 미확인이다. 오류 종료 결정은 실수집 완료·제품 실행 성공이 아니다.
- 전체 문서 영향 목록 및 단위 간 검증 취합 책임과 API 변경 감지 주기는 상류의 열린 사항이다. Garmin의 영구 보장을 요구하지 않는다.
- Drive/GitHub 실환경, 실제 ChatGPT 저장과 승인 신뢰, LLM/Calendar 전체 인수는 이 설계에서 증명되지 않았다.
