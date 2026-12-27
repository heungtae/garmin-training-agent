# Garmin Personal API 확인 근거

확인일: 2026-12-26. 공식 자료는 변경될 수 있으므로 구현 전후 현재 내용을 확인한다.

| 항목 | 상태와 근거 |
|---|---|
| 이용 대상 | 개인 자신의 Garmin Connect 자료를 위한 비상업적 Personal API. [FAQ](https://developer.garmin.com/gc-developer-program/personal/personal-faq/) |
| 키·토큰 | 개인 API 키를 `Authorization: ApiKey`로 토큰 발급 POST에 전달한다. 토큰은 최대 24시간 또는 키 만료 시까지 유효하며 refresh token은 없다. [발급 안내](https://developer.garmin.com/gc-developer-program/personal/personal-api/) · [FAQ](https://developer.garmin.com/gc-developer-program/personal/personal-faq/) |
| 목록·상세 | [공식 Swagger](https://developer.garmin.com/gc-developer-program/personal/swagger-docs/)에 목록과 ID별 상세 GET이 있다. Garmin의 [공식 Python 클라이언트](https://github.com/garmin/connect-personal-api-python/blob/main/src/garmin_personal_api/client.py)는 목록에 `start`, `limit`을 사용한다. |
| 운동 유형 | Swagger에 유형 조회가 있다. 실제 모든 유형·지표 및 각 필드의 정확성은 미검증이다. |
| 제한·재시도 | FAQ는 호출 제한이 존재하고 바뀔 수 있다고만 설명한다. 고정 수치·재시도 지연은 미확인이다. 구현 한도는 Garmin의 서비스 보장이 아닌 로컬 안전 한도다. |
| 수정·삭제 및 목록 완전성 | 안정된 순서, 페이지 중 이동, 수정·삭제 감지, 빈 페이지가 원천 전체의 영구 완전성임을 보장하는 공식 계약은 확인하지 못했다. 미확인으로 처리한다. |
| 기간·최초 이력 | 전체 과거 범위의 보장과 기간별 제한은 미확인이다. |
| 운동 ID | 공식 Swagger는 상세 조회의 ID 경로를 제공한다. 문자열 ID 전체의 허용 형식이나 중간 서버의 디코딩 방식은 확인하지 못했다. 문자열은 대소문자·선행 0을 보존하고 예약 문자를 하나의 경로 세그먼트로 인코딩한다. URL 정규화로 경로가 바뀌는 정확한 `.`·`..` ID는 전송하지 않고 오류로 남긴다. 이는 안전한 로컬 제한이며 해당 ID가 Garmin에서 지원되지 않는다는 뜻은 아니다. |

## 실조회 결과와 한계

2026-12-26 이 작업을 요청한 대화에서 허용된 계정으로 API 키→토큰 발급, 운동 유형 조회, `start=0&limit=1` 목록 조회, 반환된 항목 하나의 상세 조회가 각각 HTTP 200이었다. 목록은 JSON 배열, 상세는 JSON 객체였다. 키·토큰·식별자·응답 원문은 출력하거나 저장하지 않았다. 이는 수동 최소 조회 관측으로, 새 제품 코드·다중 페이지·종료 보장·전체 지표·거절·만료·호출 제한·변경 감지의 실제 적격성을 입증하지 않는다.

같은 날짜에 새 Rust 수집 경계의 opt-in 실제 테스트 `cargo test --locked --offline -p garmin-training-agent --test garmin_live -- --ignored`를 허용된 계정과 네트워크에서 실행해 1개가 통과했다. 이 테스트는 키로 토큰을 발급하고 목록 한 페이지와 상세 한 건을 읽어 식별자 일치까지 검사한다. 실제 응답과 식별자는 메모리에서만 사용했다. 제품 경로의 최소 정상 조회 증거이며, 페이지 전체나 오류 경로의 실환경 적격성을 뜻하지 않는다.

2026-12-26 합성된 잘못된 API 키로 토큰 발급에 한 번, 합성된 잘못된 bearer 토큰으로 운동 유형 조회에 한 번 요청하여 각각 HTTP 401을 관측했다. 인증정보와 응답 본문은 기록하지 않았다. 이는 거절의 한 사례일 뿐 만료·철회·403·429, 재시도 또는 모든 오류 조건의 보장은 아니다.

## 현재 제품 호출 경계와 한도

Rust의 `activity_collection::collect(api_key, start_offset, limits)`가 읽기 전용 호출 경계다. 현재 CLI·예약·영속 저장에는 연결하지 않았다. 성공 결과는 원천 자료를 메모리에 담으므로 호출자가 개인정보로 취급해야 한다. 민감한 응답 객체는 `Debug`를 구현하지 않는다. `next_offset`은 관측값이며 오류가 있으면 저장된 복구 커서로 취급하지 않고 원래 범위를 재확인해야 한다.

로컬 기본 한도는 페이지당 50건, 최대 20페이지, 응답당 2 MiB, 전체 60초이며 허용 범위는 각각 1~100건, 1~100페이지, 1 KiB~8 MiB, 1~300초다. 실행 전체의 응답 본문 총량은 최대 32 MiB다. 이 값은 로컬 보호 한도이며 Garmin의 요금제나 호출 한도 보장이 아니다. 응답 손실·호출 제한 등은 불완전 결과로 구분하며 빈 페이지 관찰은 `EndUnverified`로 반환해 원천 자료의 완전성을 주장하지 않는다. 기존 상세 실패가 있을 때는 기존 실패를 우선 보존한다.

## 이슈 종료에 필요한 잔여 증거

공식 근거에 없는 동작과 허용된 실환경에서 실행하지 않은 실패·경계는 미확인으로 유지한다. 정상 외 오류, 목록 페이지 종료·제한, 수정·삭제 가능성 및 지표별 계약의 증거가 충분하지 않으면 #2 전체 완료로 판단하지 않는다. 합성 HTTP 테스트는 제품의 분기 동작을 입증하며 실제 Garmin의 실패 응답 계약을 대신하지 않는다.
