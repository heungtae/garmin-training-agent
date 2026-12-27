# U2 Linux 에이전트 — Personal API 기능 설계

[unit-of-work](../../../inception/units-generation/unit-of-work.md), [requirements](../../../inception/requirements-analysis/requirements.md), [components](../../../inception/domain-design/components.md), [contract-summary](../../../inception/contract-design/contract-summary.md)와 [기존 U2 기능 설계](../../../../261115-garmin-design/construction/u2-linux-agent/functional-design/functional-spec.md)를 함께 사용한다. 이 문서는 새 intent `261226-personal-api-design`의 개정이며 동일 번호의 `261115-garmin-design` 요구사항을 덮어쓰지 않는다. 기존 기능 F01~F12, 7개 컴포넌트, 계획 승인·평가·게시와 독립 오류 경계를 유지한다. 구현 완료 또는 실제 서비스 적격성에 대한 주장이 아니다.

## WF1 — 인증과 활동 수집

1. OperationControl이 실행·정책·비밀 참조와 유한 시간/호출 예산을 확인한다. 활동/건강 자료와 키·토큰은 공개 로그에 기록하지 않는다.
2. ActivityCollection은 개인 키로 토큰을 발급하고 Bearer로 유형 목록을 조회한다. 거절·만료·철회, 429·통신 실패는 빈 활동이 아니라 실패 상태다.
3. 내부 반열림 기간을 활동 현지 시작일의 양끝 포함 검색으로 확대하고, 러닝·수영 각각 목록을 조회한다. 검색 기본값·타입·하위 유형은 공식 명세에 근거하며 다른 종목을 러닝으로 바꾸지 않는다.
4. 각 목록 ID를 정밀도 손실 없이 읽고 상세 ID와 대조한다. 중복·이동·부분 응답은 원천 자료를 임의 합치거나 삭제로 해석하지 않고 해당 실행에 남긴다. 오프셋은 관측이지 안전한 영속 재개 커서가 아니다.
5. 빈 페이지는 이 호출의 종결 관측이다. 전체 완전성의 근거가 없으면 결과를 PARTIAL로 유지하고 누락 범위를 알 수 없는 경우 전체 내부 기간을 표시한다. 영구 정렬·수정·삭제·정량 요율 보장은 요구하거나 가정하지 않는다.
6. 유효한 `sourceRevision`을 확인하고 계약에 연결할 수 없으면 사용자에게 오류를 표시한 뒤 해당 수집·분석 실행을 종료한다. 신규 스냅샷 게시와 후속 자동 처리를 중단하고 이전 유효본과 이미 확인된 성공 결과를 보존한다. Garmin의 `metadataDTO.lastUpdateDate`는 실조회에서 문자열로 관찰되었으나 그 자체로 적격 리비전임이 입증되지 않았다.

## WF2 — 분석과 필드 투영

1. 상세의 `SummaryDTO` 거리·시간·속도·심박과 러닝/수영 후보를 공식 필드·단위에 따라 읽는다. 필수 여부는 명세에 기재된 범위만 사용한다.
2. 값이 실제 0인 경우와 null/부재, 미수집, 해당 없음, 추정 및 비허용을 각각 구분한다. 수영장 단위가 안전하게 확인되지 않으면 변환하지 않는다. 원천 위치·FIT·수면/HRV 등은 기존 기본 제외와 별도 동의 조건을 따른다.
3. U1 C03/C04의 고정 버전과 현재 동의된 대상·목적·필드로 투영한다. 2.0은 전체 스키마·registry·digest와 소비자 시험 전 초안이며 새 지표를 1.0의 확장에 몰래 넣지 않는다. R-06은 사용자 판단에 따라 검토 지적에서 제외됐으며 1.0/2.0 변환 해석 차이가 해결됐다는 의미는 아니다.
4. sourceRevision의 안전한 연결이 없는 현재 상태에서는 WF1의 오류 종료가 우선한다. PARTIAL 합성 사례는 필수 계약을 충족할 수 있는 조건부 설계 사례이지 현재 실제 게시 가능성을 뜻하지 않는다.

## WF3 — 로컬 확정과 대상별 게시

1. DataAccessPolicy가 현재 사용자 동의와 목적·필드·각 전송 경로의 권한을 검증한다. 미확인이나 철회 시 해당 신규 전송을 보류한다.
2. 로컬 확정 실패 시 기존 유효본을 유지하고 외부 게시를 진행하지 않는다. 대상이 Drive와 GitHub일 때 각 시도는 독립적인 confirmed·failed·unknown·conflict 상태를 갖는다.
3. 응답 유실은 UNKNOWN으로 보존하고 원격 상태·고정 참조를 대조하기 전 성공 선언이나 무조건 재생성을 금지한다. 성공한 다른 대상과 사용자 수정본을 덮어쓰지 않는다.
4. 이전 U2 설계의 목표·계획 수신, 버전·승인·안전 판정, LLM 평가 및 Calendar 게시 F07~F12를 유지한다. 승인 증명·실제 지원이 불명확하면 해당 자동화를 보류한다.

## WF4 — API 갱신 대응과 상태

U2는 공식 Swagger와 소비 프로필을 대조해 확인일·출처·변경 항목을 기록하고 U1 계약·U2 수집·U3 소비 및 저장/검증 영향에 연결한다. 필드 삭제·타입 변경·인증 장애 시 기존 유효본을 지키고 영향 기능을 보류한다. 합성 회귀와 승인된 최소 실조회 결과는 서로 다른 증거로 기록한다. 검사 주기와 운영 담당을 확정하지 않았으며, 이를 제조사의 고정 보장으로 대체하지 않는다.

상태 전이: PENDING → RUNNING → FINISHED 또는 PARTIAL 또는 ERROR. 토큰·상세·자료 오류는 ERROR/PARTIAL로 구분하고 유효 revision 확인 불가 시 ERROR로 끝낸다. 각 PublicationAttempt는 PENDING → CONFIRMED, FAILED, UNKNOWN 또는 CONFLICT이고 UNKNOWN은 원격 대조 전 CONFIRMED가 아니다. 전달 성공이 원천 완전성을 뜻하지 않는다.

## Entity Relationship Diagram

```mermaid
erDiagram
    SourceQuery ||--|| CollectionRun : scopes
    CollectionRun ||--o{ ActivityObservation : observes
    ActivityObservation ||--o{ MetricObservation : contains
    CollectionRun ||--o{ PublicationAttempt : initiates
    PolicyGrant ||--o{ PublicationAttempt : governs
```

텍스트 대체: 검색 하나는 실행 하나에 연결되고, 실행은 여러 활동 관측과 대상별 게시를 갖는다. 각 활동은 여러 지표 관측을 가지며 각 게시 시도는 정책 grant를 따른다. 모델의 정본은 [entities.md](entities.md)다.

## Rules Summary

| 규칙 | 결과 |
|---|---|
| BR1.1~BR1.3 | 개인 범위·공식 근거·안전한 인증 |
| BR1.4~BR1.6 | 러닝/수영 기간·지표 상태·불완전성 및 리비전 오류 종료 |
| BR1.7~BR1.8 | 독립 저장과 검증 증거 분리 |

규칙의 정본과 FR별 연결은 [rules.md](rules.md), [traceability.json](traceability.json)이다.

## 검증 계획

| 구분 | 조건·입력 | 기대 결과 | 현재 증거 |
|---|---|---|---|
| Swagger 대조 | 인증·유형·목록·상세의 경로/응답과 각 지표 | 2026-12-27 관측 명세와 차이·미확인 기록 | 계약 설계 문서 대조; 향후 변경 재검증 미실행 |
| 합성 수집 | 시간대 경계, 중복·순서 변경·빈 페이지·상세 실패 | 유효 자료 보존, PARTIAL·전체 미확인 기간 표시, 삭제 추정 금지 | 설계 사례, 실행 미완료 |
| 합성 리비전 | null·부재·미검증 후보 | 오류 표시, 실행 종료, 신규 게시 없음, 이전 유효본 보존 | 설계 사례, 실행 미완료 |
| 합성 지표/정책 | 0·null·미수집·unknown unit·동의 철회 | 상태와 단위 구별, 비허용 withheld, 외부 전송 차단 | 설계 사례, 실행 미완료 |
| 합성 저장 실패 | 로컬 실패, Drive 성공/GitHub 실패, 응답 유실 및 충돌 | 대상별 상태, 성공/기존 자료 보존, UNKNOWN 대조 후 재개 | 설계 사례, 실행 미완료 |
| Garmin 실조회 | 사용자 승인된 개인 키, 러닝·수영 각 한 건 | HTTP 상태·형태·필드 존재만 비식별 확인 | 2026-12-27 제한 관측; 모든 계정·모든 지표·오류·수정 보장 미검증 |
| Drive/GitHub 실환경 | 계정별 권한·비공개 대상·부분 실패 | 실제 저장·충돌·복구를 독립 증명 | 이번 설계 미실행 |
| 전체 경로 | 실제 승인·U1 버전·U3 지원·안전·Calendar | 전 범위 승인 및 게시 경계에 부합 | 미실행; 각 미해소 외부 조건 별도 판정 |

현재 별도 미커밋 Rust 수집 경계는 토큰·목록·상세 조회가 있으나 CLI·예약·저장과 연결되지 않은 작업이다. 이 문서가 구현 또는 제품 통합이 끝났다고 주장하지 않는다. 오류 본문·활동 ID·건강 수치·키·토큰을 검증 자료에 저장하지 않는다.
