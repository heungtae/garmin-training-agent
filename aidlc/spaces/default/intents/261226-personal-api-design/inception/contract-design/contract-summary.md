# Garmin Personal API 개정 교환 계약

이 문서는 기존 intent `261115-garmin-design`의 [교환 계약 전체](../../../261115-garmin-design/inception/contract-design/contract-summary.md)를 기준으로 하는 개정 문서다. 기존 C01~C08, P01~P04, 승인·공유 정책·수치 규범과 음성 사례는 이 문서가 명시적으로 바꾸지 않는 한 유지한다. 기존 P05의 `BLOCKED_CONTRACT_UNAVAILABLE`과 공식 상세를 확보하지 못했다는 서술만 아래 P05 관찰로 대체한다. 과거 기록을 수정하거나 실제 연동 적격성을 확정하는 뜻은 아니다. [단위](../units-generation/unit-of-work.md), [의존 관계](../units-generation/unit-of-work-dependency.md), [개정 요구사항](../requirements-analysis/requirements.md)과 함께 읽는다. 같은 번호의 기존 FR과 이번 intent FR은 별개다.

## 계약 목록 및 소유

| # | Provider Unit | Consumer | Mechanism | Owner |
|---|---|---|---|---|
| C01 | U1 | U2 | 고정 버전 공유 JSON Schema와 사례 | U1 |
| C02 | U1 | U3 | 같은 버전 공유 JSON Schema와 사례 | U1 |
| C03 | U2 AnalysisPublication | U3 및 허용된 외부 도구 | Drive/GitHub 분석 JSON | U1 명세, U2 생산 |
| C04 | U2 DataAccessPolicy | U2 전송 모듈, U3 | 공유 정책 JSON | U1 명세, U2 원 정책 |
| C05 | U3 CoachingWorkflow | U2 PlanAdmission | Drive 목표·계획 JSON | U1 명세, U3 작성 |
| C06 | U3 승인 의사 | U2 PlanAdmission | 독립 검증 대상 승인 선언 | U1 명세, U2 신뢰 판단 |
| C07 | U3 | U2 PlanAdmission·CalendarDelivery | 폐기·교체·취소 요청 JSON | U1 명세, 처리 소유자 |
| C08 | U2/U3 결과 소유자 | 허용된 U2/U3 및 사용자 | 처리 결과 JSON | U1 명세, 결과 소유자 |
| P01~P04 | 외부 Drive·GitHub·Calendar·LLM | U2 또는 허용된 U3 | 기존 외부 연결 프로필 | 각 공급자 API, U2 소비 프로필 |
| P05 | 외부 Garmin Personal API | U2 ActivityCollection | HTTPS 조회 및 인증 | Garmin 원천 명세, U2 소비 프로필 |

P01~P05는 외부가 제공하고 이 제품이 소비하는 경계다. 이 설계가 새로운 공개 서버 API를 제공하는 것은 아니다. 기존 계약의 상세 JSON Schema와 운영 규칙은 위 기준 문서의 같은 계약 ID를 사용하며, 다음 블록은 참조할 기준을 명시한다. 이것은 원본 스키마를 복사하거나 새 버전을 발행한 것이 아니다.

```yaml
shared_contract_registry:
  dialect: JSON-Schema-2020-12
  version: 1.0.0
  source: ../../../261115-garmin-design/inception/contract-design/contract-summary.md
  contracts:
    C01: {provider: U1, consumer: U2, definition: C01}
    C02: {provider: U1, consumer: U3, definition: C02}
    C03: {provider: U2, consumer: U3, definition: C03}
    C04: {provider: U2, consumer: [U2, U3], definition: C04}
    C05: {provider: U3, consumer: U2, definition: C05}
    C06: {provider: U3, consumer: U2, definition: C06}
    C07: {provider: U3, consumer: U2, definition: C07}
    C08: {provider: [U2, U3], consumer: [U2, U3], definition: C08}
  external_profiles:
    P01: Google-Drive
    P02: GitHub-repository-contents
    P03: Google-Calendar
    P04: OpenAI-compatible-plan-evaluation
```

## P05 — Garmin Personal API 관찰과 소비 계약

출처는 Garmin [Swagger](https://developer.garmin.com/gc-developer-program/personal/swagger-docs/), [FAQ](https://developer.garmin.com/gc-developer-program/personal/personal-faq/), [공식 Python 클라이언트](https://github.com/garmin/connect-personal-api-python)다. 2026-12-26 관찰은 OpenAPI 3.0.1, API 1.0.0, 28개 경로·112개 스키마다. 추출 JSON을 키 정렬·compact·UTF-8로 직렬화한 SHA-256은 `e51bd1962e7200704d1e7ce9a4e243fa85c35695452a36f16f57f5edca4096f9`이다. 이는 비교 지문이며 미래의 Garmin 서비스 보증이 아니다.

아래는 관련 요청의 **소비자 프로필 발췌**이며 완전한 Garmin OpenAPI 사본, 모든 응답 필드의 필수성 또는 공식 SLA가 아니다.

```yaml
profile: P05
provider: Garmin-Personal-API
consumer: U2-ActivityCollection
observed_api_version: 1.0.0
requests:
  token:
    method: POST
    path: /personalapitoken-service/personal-api/personal-api-key/token
    authorization: ApiKey
  activity_list:
    method: GET
    path: /activitylist-service/activities/search/activities
    authorization: Bearer
    query:
      start: {type: integer, observed_default: 0}
      limit: {type: integer, observed_default: 99}
      activityType: {role: parent-activity-type}
      activitySubType: {role: child-activity-type}
      startDate: {role: inclusive-local-start-date}
      endDate: {role: inclusive-local-start-date}
  activity_detail:
    method: GET
    path: /activity-service/activity/{activityId}
    authorization: Bearer
    activityId: opaque-path-segment
```

키를 `Authorization: ApiKey` 방식으로 사용해 토큰을 발급하고 이후 Bearer 토큰으로 조회한다. 토큰은 최대 24시간 또는 키 만료 중 빠른 시점까지이며 refresh token은 없다. 키 철회는 관련 토큰을 무효화한다. 키·토큰 값, 실제 ID·건강 원문을 로그나 증거에 기록하지 않는다. 서버 주소는 계정 설정과 공식 자료를 확인하고 무단 리디렉션으로 비밀을 보내지 않는다.

운동 관련 추가 경로는 후속 U2 설계에서 공식 28개 경로를 용도별로 분류한다. 사용자 내부의 시작 포함·끝 제외 기간을 Garmin 로컬 시작일 양끝 포함 검색으로 바꿀 때 시간대·경계 중복을 처리하고 실제 자료의 필터링 결과를 보존한다. 목록의 빈 페이지는 그 시점의 관측일 뿐 원천 전체의 완전성·정렬·변경/삭제 감지를 보증하지 않는다. 중복·부분 실패·확인되지 않은 종료는 미완료 또는 불확실 상태로 남긴다.

### P05 요청·응답 및 식별자 연결

2026-12-27에 공식 Swagger 번들을 다시 읽은 결과 위 SHA-256과 동일했다. Swagger에는 아래 세 조회 경로가 있지만 토큰 발급 경로는 포함되지 않는다. 토큰 발급은 [Garmin Personal API 안내](https://developer.garmin.com/gc-developer-program/personal/personal-api/)와 아래 실조회에 근거하며 Swagger에 없는 성공·오류 형식을 발명하지 않는다.

| 요청 | 공식 명세의 성공 응답 | 공식 명세의 오류 응답 | 연결과 소비 규칙 |
|---|---|---|---|
| `POST /personalapitoken-service/personal-api/personal-api-key/token` | Swagger에 없음. 개인 키 인증; 실조회에서 200과 비어 있지 않은 텍스트 토큰 관찰 | Swagger에 없음; 별도 기존 합성 잘못된 키 실조회에서 401 관찰 | `Authorization: ApiKey <key>`; 토큰은 메모리에만 유지하고 이후 Bearer로 사용. 명세에 없는 응답 본문은 미확인 |
| `GET /activity-service/activity/activityTypes/simple` | 200: JSON 배열, 항목 `SimpleActivityTypeDTO` (`key`: string, `parent`: string 또는 부모 유형에서 null이라고 설명) | Swagger에 별도 오류 응답 미기재 | 유형 키와 부모를 확인해 running/swimming 필터를 구성. 항목 필드의 필수성은 미기재 |
| `GET /activitylist-service/activities/search/activities` | 200: `SummarizedActivityDTO` 배열; 해당 검색 조건에 결과가 없으면 빈 배열 | 400 잘못된 유형·하위 유형/경계, 401 인증, 403 권한, 500 서버 오류 | 항목 `activityId`: integer/int64. `activityType`은 `ActivityTypeDTO`; 목록에서 ID를 손실 없이 확보해 상세 요청에 사용. `required` 미기재 |
| `GET /activity-service/activity/{activityId}` | 200: `ActivitySummaryDTO` 객체, `activityId`, `activityTypeDTO`, `summaryDTO` 등 | 400 ID 누락/잘못됨, 401 인증, 403 권한, 404 해당 ID 없음, 500 서버 오류 | 경로 `activityId`: 필수 integer/int64. 목록 ID와 상세 `activityId`가 다르거나 누락되면 오류·부분 수집으로 보존 |

공식 타입이 int64이므로 JSON 수치를 부동소수점으로 읽어 반올림하지 않고 정수 원문을 손실 없이 파싱해 내부 불투명 식별자로 변환한다. 예외적 문자열 수용은 기존 구현의 로컬 방어이며 Garmin 공식 타입이나 지원 보장이 아니다. 로컬 시작과 GMT 문자열은 각각 오프셋 접미사가 없으므로 명세대로 해석하고 실제 시간대 확정 없이 오프셋을 만들어내지 않는다. 429는 일반적 대응 대상이지만 위 Swagger의 해당 경로 오류 목록에 기재된 응답으로 주장하지 않는다.

**승인된 실조회, 2026-12-27:** 개인 키로 토큰을 발급하고 유형 조회 및 running/swimming 각각 목록 1건·상세 1건을 읽었다. 토큰·유형·두 종목 목록·두 상세는 각각 HTTP 200, 유형/목록은 배열, 상세는 객체였고 양쪽 목록과 상세의 정수 ID가 일치했다. 인증정보·ID·지표 값은 기록하지 않았다. 첫 토큰 시도에서 `Accept: application/json`은 406이었고 `Accept: */*` 재시도는 200이었다. 이 제한된 관측을 모든 계정·미래 서비스의 보장으로 확대하지 않는다.

## C03·C04 및 소비자 영향

U2는 `ActivitySummaryDTO`와 `SummaryDTO`의 러닝·수영 후보 필드를 원천, JSON 형식, 단위 근거, 목적, 부재·null과 공유 허용 여부에 따라 후속 필드 표에서 구분한다. 해당 DTO에 `required` 목록이 없다는 관찰은 실제 필드가 항상 제공된다는 뜻이 아니다. 미수집·미제공·0·추정은 구분하며, 확인되지 않은 단위나 필드의 존재를 새 스키마 사실로 만들지 않는다.

기존 C03의 `COMPLETE`는 공급자의 전체 자료가 완전하다는 주장으로 쓰지 않는다. 원천 종료를 확인할 수 없을 때는 기존 규칙을 적용해 `PARTIAL`, `missingPeriods=[period]`로 나타낼 수 있다. 개인 데이터 공유는 C04의 현재 정책·대상·목적·동의 확인을 거치며 위치·FIT·수면/HRV 등은 기존 기본 제외 및 별도 동의 경계를 유지한다. U3는 확인된 불완전성·시점과 한계를 안내한다.

### 미확인 종료의 C03 판정과 합성 사례

U2가 한 기간을 조회했고 빈 페이지를 보았으나 원천 완전성의 근거가 없으면 유효한 결과가 있더라도 `completeness=PARTIAL`, `missingPeriods=[period]`로 전송한다. `sourceCollectedAt`은 실제 조회 시각, `activities`와 집계는 확인된 유효 자료만 담는다. 누락 범위 전체는 어느 날짜가 빠졌는지 모른다는 보수적 표현이지 확인된 활동을 삭제하라는 뜻이 아니다. `EMPTY`·`COMPLETE`로 승격하지 않는다. 조회 자체를 한 번도 수행하지 않았다면 기존 `NEVER_COLLECTED` 규칙을 적용한다. U3는 전체 기간에 누락 가능성이 있고 보이는 결과가 전체가 아닐 수 있다고 안내하며, 수신 완료와 원천 완전성을 구분한다. U1은 같은 사례의 합성 입력·기대 결과를 제공하고 U2/U3는 각각 독립적으로 확인한다.

합성 예: `[2026-01-01, 2026-02-01)`의 운동 1건과 빈 후속 페이지를 관측했으나 원천 종료가 보장되지 않으면 해당 활동을 유지하고 `PARTIAL`·전체 기간 누락으로 표시한다. 모든 상세 파일이 도착해도 U3는 이를 `COMPLETE`로 바꾸지 않는다. 반대로 조회하지 않은 기간은 운동 0건의 정상 `EMPTY`로 표현하지 않는다. 해당 규칙은 명세 수준의 예상 결과이며 이 개정에서 실행된 시험은 아니다.

### 러닝·수영 지표 대응

다음 타입과 단위는 2026-12-27 Swagger의 `ActivitySummaryDTO.summaryDTO → SummaryDTO` 설명 기준이다. 모든 행은 필수 목록이 없고, 실계정·활동별 제공 여부는 별개다. `number`는 Swagger의 `number/double`, `integer`는 `integer/int32`다. C03의 수치들은 U1의 Decimal 문자열 및 단위 계약으로 검증 가능한 경우에만 변환한다. 공통 원칙: 허용된 값이 없거나 null이면 `missing`, 수집하지 않았으면 `not_collected`, 측정된 0은 `observed` 0, 정책에서 금지되면 원래 상태가 드러나지 않도록 `withheld`다. 지표별 서비스 공유는 C04의 명시된 대상·목적·동의 없이는 허용하지 않는다.

| 종목 | Swagger 필드 | 타입·단위 근거 | C03 1.0 대응 및 처리 |
|---|---|---|---|
| 공통 | `distance` | number, m | `metrics.distance`, 동일 단위 |
| 공통 | `duration` | number, s | `metrics.duration`, 동일 단위; 움직임/경과시간과 혼동 금지 |
| 공통 | `movingDuration`, `elapsedDuration` | number, s | 기존 고정 metrics 슬롯 없음; 별도 계약 전 외부 전달하지 않음 |
| 공통 | `averageSpeed` | number, m/s | `metrics.speed`, 단위 호환 검사 후 전달; pace는 기존 수치 규범으로만 유도하고 0 분모를 거절 |
| 공통 | `averageHR` | number, beats/min | `metrics.heartRate`, U1의 단위 허용 목록과 의미 확인 후 전달 |
| 러닝 | `averageRunCadence` | number, steps/min | C03 1.0 고정 슬롯 없음; 새 계약 전 외부 전달하지 않음 |
| 수영 | `averageSwimCadence` | number, strokes/min | C03 1.0 고정 슬롯 없음; 새 계약 전 외부 전달하지 않음 |
| 수영 | `poolLength`, `unitOfPoolLength.unitKey` | number, 단위는 UnitDTO의 대소문자 구분 `unitKey` | 고정 슬롯 없음. 단위 미확인이면 변환하지 않음; 외부 전달은 새 계약 필요 |
| 수영 | `numberOfActiveLengths`, `totalNumberOfStrokes` | integer, 각각 길이 수·스트로크 수 | 고정 슬롯 없음; 새 계약 전 외부 전달하지 않음 |
| 수영 | `averageStrokes` | number, 활성 길이당 평균 스트로크 수 | 고정 슬롯 없음; 새 계약 전 외부 전달하지 않음 |
| 수영 | `averageSWOLF` | number, SWOLF; 원문에 별도 물리 단위 미기재 | 고정 슬롯 없음; 새 계약 전 외부 전달하지 않음 |

활동 ID·종목·시각은 각각 `activityId`, `activityTypeDTO`, `summaryDTO.startTimeGMT`/`startTimeLocal`에서 가져오되 C03의 `activityId`, `sport`, 오프셋 포함 `startedAt` 형식을 검증한다. C03의 `additionalProperties: false` 및 extension 제한을 우회해 케이던스·수영 지표를 숨겨 넣지 않는다. 아래 개정안은 별도 버전으로 구현·검증되기 전까지 배포된 계약이 아니다.

위 실조회에서 러닝 1건의 공통 거리·시간·속도·심박·러닝 케이던스는 숫자로 제공되었다. 수영 1건의 공통 지표와 수영 케이던스·수영장 길이·길이 수·스트로크·SWOLF가 제공되었고 `unitOfPoolLength`는 객체였다. 이는 각 한 건의 필드 존재/타입 관찰이며 값, 단위 정확성, 모든 활동의 제공 또는 실제 제품 변환의 성공을 증명하지 않는다.

### 필수 sourceRevision 오류 및 실행 종료

사용자 결정: 유효한 C03 `sourceRevision`을 원천에서 확인하고 계약에 맞게 연결할 수 없으면 **오류를 표시한 뒤 해당 수집·분석 실행을 종료**한다. 임의 리비전을 만들거나 기존 값을 재사용해 성공으로 표시하지 않는다. 실패한 실행의 신규 분석 스냅샷 게시와 후속 자동 처리를 중단하고, 이전 유효본·이미 확인된 대상별 결과는 보존한다. 오류는 비밀·실제 ID·건강 수치 없이 원인과 재확인 조치를 알린다. 이 종료 규칙은 그 활동을 조용히 건너뛰고 완전한 결과로 게시하는 것을 허용하지 않는다.

공식 Swagger에는 `ActivitySummaryDTO.metadataDTO.lastUpdateDate`가 UTC 시각 문자열로 기재되어 있다. 2026-12-27 러닝과 수영 각 1건의 상세에서 해당 필드가 문자열로 존재하는 것은 확인했지만, 이것이 모든 변경을 식별하는 유일한 리비전이라는 보장은 확인되지 않았다. 따라서 이 필드가 있다는 사실만으로 C03 `sourceRevision`의 적격성이 성립하거나 수정·삭제 감지가 보장된다고 판단하지 않는다. 원천 대응의 의미와 안전한 변환이 검증되지 않은 현재 상태에서는 관련 실행을 오류로 종료한다.

합성 검증: (1) 필수 리비전이 없거나 null이면 오류 표시·실행 종료·신규 게시 없음, (2) 리비전 후보만 있고 대응 적격성이 확인되지 않아도 같은 결과, (3) 이전 유효본은 그대로 유지, (4) 안전한 대응이 후속 검증된 경우에만 해당 사례를 별도 계약 적합성 시험으로 확인한다. 이는 Garmin이 영구적인 버전을 보장해야 한다는 요구가 아니며 실제 제품에서 아직 실행된 검증 결과도 아니다.

### C03/C04 2.0 지표 교환 개정안

U1이 C03 분석 문서와 C04 공유 정책의 **2.0.0 초안**을 함께 소유한다. 현재 1.0.0은 불변이며 2.0.0은 새 스키마 식별자·고정 registry·배포 digest와 U2/U3 적합성 검증을 마치기 전 사용하지 않는다. 1.0 소비자는 2.0을 거절하고, 2.0 생산자는 1.0으로 내보낼 때 새 지표를 제거한 뒤 1.0의 정책·투영·새 snapshotId/digest 규칙을 다시 적용한다. 정책 자체를 1.0으로 암묵적 축소하거나 새 지표를 `extensions`에 넣지 않는다. 기존 계획·승인 계약은 변경하지 않는다.

아래는 1.0 공통 `Metric`의 상태·필수 필드·조건을 유지한 **규범적 변경 목록**이다. U1은 배포 전 전체 JSON Schema와 적합성 사례를 생성해야 한다. 새 Activity의 `metrics` 고정 슬롯은 기존 다섯 개에 아래 일곱 개를 더하며 모두 필수다. 각 슬롯은 기존처럼 `state`, `quantity`, `sourceRef`, `calculationBasis` 네 필드를 갖고 추가 필드를 거절한다. `observed`/`computed`/`estimated`는 quantity가 있어야 하고 나머지 상태는 null이어야 한다. `observed`는 sourceRef가 필요하고 calculationBasis는 null, `computed`는 sourceRef와 계산 근거가 필요하다. `withheld`는 quantity·sourceRef·calculationBasis 모두 null이다. 모든 값은 기존 `GTA-NUMERIC-1`을 따르는 음수 아닌 십진 문자열이다.

```yaml
contract_delta:
  schema_version: 2.0.0
  compatibility: breaking
  activity_metrics:
    runCadence: {source: averageRunCadence, unit: steps/min, grant: activity.runCadence}
    swimCadence: {source: averageSwimCadence, unit: strokes/min, grant: activity.swimCadence}
    poolLength: {source: poolLength, unit: m, grant: activity.poolLength}
    activeLengths: {source: numberOfActiveLengths, unit: count, grant: activity.activeLengths}
    totalStrokes: {source: totalNumberOfStrokes, unit: count, grant: activity.totalStrokes}
    averageStrokesPerLength: {source: averageStrokes, unit: strokes/length, grant: activity.averageStrokesPerLength}
    averageSwolf: {source: averageSWOLF, unit: swolf-score, grant: activity.averageSwolf}
```

`swolf-score`는 이 교환 계약에서 값을 구별하기 위한 로컬 라벨이며 Garmin이 물리 단위를 정의했다는 뜻이 아니다. `steps/min`, `strokes/min`, `strokes/length`, `swolf-score`는 2.0 Quantity의 새 허용 단위이며 슬롯마다 표에 적힌 단위만 허용한다. 횟수는 정수만 허용한다. 수영장 길이는 원천 `unitOfPoolLength.unitKey`가 정확히 `meter`인 경우만 m로 동일 변환한다. 다른 키, null 또는 부재는 단위 변환을 추정하지 않고 `missing`으로 두며 원천 단위 지원 추가는 별도 검증한다. 실제 원천 값 0은 observed 0이며 null/부재를 0으로 바꾸지 않는다. 러닝 전용 슬롯은 수영에서, 수영 전용 슬롯은 러닝에서 `not_applicable`로 채운다. 원천에서 수집하지 않았다면 `not_collected`, 수집했으나 없거나 값·단위가 안전하지 않으면 `missing`으로 구분한다.

C04 2.0은 표의 일곱 grant 경로를 각각 추가한다. 기본 4개 메타데이터 grant와 별도로 각 실제 전송 경로·목적·대상에 대한 명시적 동의가 필요하다. 미허용 지표는 값의 존재 여부와 무관하게 `withheld`로 투영하고 원천 값·식별자·계산 근거를 다른 필드나 설명으로 노출하지 않는다. U2는 정책 최신성과 경로별 grant를 확인해 투영하고, U3는 동일한 2.0 명세 및 C04 grant를 재검증하여 허용된 상태만 소비한다. 수신자가 2.0을 지원하지 않거나 동의·최신성이 불명확하면 해당 신규 전송을 중단한다.

합성 사례: 러닝 케이던스가 170이고 해당 grant가 허용되면 U2는 `runCadence`를 `observed`, `quantity={value: "170", unit: "steps/min"}`로 제공하고 U3는 러닝 지표로 읽는다. 같은 입력에 grant가 없으면 `withheld`와 세 null만 보내고 U3는 값을 추론하지 않는다. 수영의 activeLengths가 실제 0이면 `observed` 0, 필드가 null이면 `missing`이며 수영장 단위가 미확인이면 poolLength도 `missing`이다. 잘못된 단위·음수·허용되지 않은 추가 필드·1.0 소비자의 2.0 수신은 거절한다. 이 사례는 합성 설계 사례이며 실행 완료를 뜻하지 않는다.

2026-12-27 사용자 승인 실조회에서 러닝과 수영 각 1건의 목록·상세는 성공했고 위 지표의 필드 존재 및 자료형만 확인했다. 단위 키의 실제 값이나 운동 값은 기록하지 않았으며, 위 개정안의 동의·변환·수신 동작은 실환경에서 아직 검증하지 않았다.

## 오류·호환 및 회복

| 상황 | 계약상 처리 |
|---|---|
| 키 부재·거절·철회·만료 | 해당 조회를 실패로 기록하고 재인증 안내. 성공이나 빈 운동으로 바꾸지 않음 |
| 429·네트워크·서버 장애·시간 제한 | 공급자 지시가 있으면 따르고 유한 예산 내 재시도, 한도 초과 시 미완료와 재개 조건 보존. 고정 요율을 가정하지 않음 |
| 페이지 중복·순서 변경·부분 응답·상세 실패 | 식별자 보존, 안전한 중복 처리와 실패 범위 기록. 삭제 또는 완전 수집으로 추정하지 않음 |
| Drive/GitHub 충돌·응답 유실·부분 성공 | 대상별 결과를 구분하고 이전 유효본과 성공 대상을 보존. 미확인 쓰기를 성공으로 선언하거나 무조건 재생성하지 않음 |
| 알려지지 않은 버전·권한 필드·정책 최신성 불명 | 기존 계약의 등록 버전·권한 규칙대로 처리 보류. 안전한 확장만 기존 `extensions` 범위에서 처리 |

U1은 공유 명세와 사례를, U2는 외부 소비 프로필과 실행을, U3는 워크플로를 소유한다. 배포된 기존 1.0.0을 같은 이름으로 변경하지 않는다. 의미·필수 구조·단위·허용 필드·승인 범위의 파괴적 변경은 새 주요 버전과 양 소비자의 호환성 평가가 필요하다. 알 수 없는 권한 필드를 무조건 무시하지 않는다. Garmin API 변경 시 U2가 공식 자료를 재확인하고 각 단위 영향·회귀 결과 및 필요한 새 버전을 기록한다. 감지 주기·담당 운영 방식은 아직 구체화되지 않았다.

## 검증 계획과 미해소 조건

| 대상 및 조건 | 기대 결과와 증거 | 현재 상태 |
|---|---|---|
| 공식 문서 스냅샷과 P05 | 경로·인증·필드의 관찰과 미확인을 출처·시각에 연결 | 2026-12-26 관찰, 추후 변경 감지 필요 |
| 합성 페이지·종목·기간·값 부재 | 중복·경계·부분 실패 및 0/부재를 구별하고 완전성 과장 없음 | 이 계약 개정에서 미실행 |
| 합성 인증·429·통신 및 저장 실패 | 비밀 제외, 유효본 보존, 대상별 결과와 재시도 범위 구분 | 이 계약 개정에서 미실행 |
| 사용자 승인된 최소 Garmin 실조회 | 인증·조회 관측과 필드 실제 제공을 비식별 요약으로 기록 | 기존 별도 작업의 관측과 구별; 이 개정 전체의 검증은 미완료 |
| 실제 Drive·GitHub 및 ChatGPT | 계정별 권한·저장·읽기·충돌과 지원 경로 확인 | 미검증 |
| 문서/API 변경 후 회귀 | 출처 지문 비교, 영향 계약 및 각 단위 재검증 | 절차·책임 및 실행 시점 상세화 필요 |

| Contract | Question | Blocks |
|---|---|---|
| C03/P05 | 원천 미확인 종료는 기존 PARTIAL·전체 기간 누락으로 표현한다. 구체 합성 사례의 구현 시험은 미실행 | 실제 구현 적격성 |
| P05 | 관련 운동 추가 경로와 계정별 필드 제공 범위는 일부만 확인 | 해당 추가 수집·변환의 구현 적격성; 문서 개정 자체는 계속 가능 |
| C03/C04 | 2.0 지표·동의 개정안의 전체 JSON Schema, registry, digest 및 U2/U3 합성·호환 시험이 미완료 | 해당 지표의 외부 교환 |
| C03 | 필수 sourceRevision의 원천 대응이 아직 검증되지 않음. 확인 불가 시 사용자 결정에 따라 오류 표시 후 실행 종료 | 해당 실행의 신규 분석 게시 및 후속 자동 처리 |
| C06/C07 | 승인 발급·검증 및 철회 경로의 신뢰가 검증되지 않음 | 자동 Calendar 게시·변경·취소 |
| C04/C08 | U3의 정책 최신성 및 결과 위치·권한·최신성 확인 경로 | 해당 외부 전송과 결과 확정 안내 |
| P01~P04 | 실제 계정 권한·저장·읽기 및 LLM/Calendar 지원 | 각 실제 연동 인수 |
| 전체 검증 | 전체 문서 영향 목록과 교차 단위 검증의 취합·완결 책임 및 API 변경 감지 주기 | 전체 설계의 누락 없는 인수 판정 |

Garmin의 페이지 종료·정렬·수정/삭제 감지·고정 요율에 관한 별도 보장 획득은 설계 종료 조건이 아니다. 실제 적격성과 설계 문서 승인은 별도로 판단한다.
