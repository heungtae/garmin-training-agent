# Garmin Personal API 계약 및 수집 요구사항

## 목표와 출처

GitHub [#2](https://github.com/heungtae/garmin-training-agent/issues/2)의 공식 인증·수집 계약과 실제 조회 근거를 정리하고, 승인된 범위의 제품 조회 기능을 구현한다. 범위는 [작업 목표](../../ideation/intent-capture/intent-statement.md)와 [답변](requirements-analysis-questions.md)을 따른다. 기존 제품 요구사항 FR2.1~FR2.9와 U2 수집 계약은 [승인 요구사항](../../../261115-garmin-design/inception/requirements-analysis/requirements.md) 및 [기능 설계](../../../261115-garmin-design/construction/u2-linux-agent/functional-design/functional-spec.md)를 참고한다.

## 기능 요구사항

### FR1 — 공식 인증

Garmin Personal API 키에서 공식 토큰 발급 경로로 액세스 토큰을 얻고, 해당 토큰으로 인증된 조회를 수행한다. 키 부재·거절·토큰 만료·통신 실패를 성공과 구분한다. 토큰을 재발급할 때 기존 요청 결과를 위장하지 않는다. 정상 및 오류는 합성 테스트로 확인한다. 출처: [Garmin Personal API](https://developer.garmin.com/gc-developer-program/personal/personal-api/), [FAQ](https://developer.garmin.com/gc-developer-program/personal/personal-faq/), 답변 Q1.

### FR2 — 운동 목록과 상세

공식 명세가 제공하는 운동 목록 및 식별자별 상세를 조회하는 제품 수집 경계를 구현한다. 각 응답의 성공·실패와 부분 실패를 구분하고, 목록 실패나 상세 실패를 운동이 없다는 증거로 취급하지 않는다. 빈 목록과 하나 이상의 결과, 상세 실패를 합성 테스트한다. 출처: [Swagger](https://developer.garmin.com/gc-developer-program/personal/swagger-docs/), 답변 Q1, 기존 FR2.2.

### FR3 — 페이지와 유한 실행

공식 명세에서 확인한 페이지 매개변수를 사용하고, 확인된 종료 조건에 따라 페이지를 처리한다. 페이지 수·응답 크기·실행 시간을 유한하게 제한하며, 제한 도달, 반복 페이지 또는 종료 조건 미확인 시 불완전 상태를 반환한다. 한 페이지 성공으로 전체 수집 완료를 주장하지 않는다. 정상·빈 페이지·반복·한도 및 중간 실패를 합성 테스트한다. 출처: 답변 Q1 및 Q2, 기존 FR2.2와 FR2.8.

### FR4 — 계약과 실증 증거

공식 문서를 근거로 접근 자격, 인증·재발급, 조회 경로, 페이지, 기간·한도, 수정·삭제 확인 가능성, 지원 지표와 오류를 지원·미지원·미확인으로 구분해 기록한다. 허용된 계정의 최소 인증·목록·상세 조회 결과와 실행 시점, 합성 시험 및 미실행 사항을 분리한다. 관측 결과와 공식 보장을 혼동하지 않는다. 출처: [#2](https://github.com/heungtae/garmin-training-agent/issues/2), 답변 Q2.

### FR5 — 불확실한 원천 동작

공식 계약이나 확인된 증거가 없는 변경·삭제·한도 동작은 추측해 구현하지 않는다. 원천의 삭제 또는 완전한 동기화를 단정하지 않으며 미확인 상태를 전파한다. 출처: 답변 Q2 및 기존 FR2.3·FR2.5.

## 비기능 요구사항

### NFR1 — 비밀과 개인 데이터 보호

인증정보와 토큰을 소스·명령 인자·로그·테스트 결과에 노출하지 않는다. 실제 건강·활동 원문과 식별자를 저장소 또는 로그에 남기지 않는다. 테스트는 합성 자료를 사용하고, 허용된 실조회에서는 결과 상태만 기록한다. 출처: `AGENTS.md`, 답변 Q1.

### NFR2 — 오류와 자원 경계

외부 호출에는 유한한 시간·응답 크기·페이지 한도를 적용한다. 인증 오류, 호출 제한, 서버·네트워크 오류, 파싱 오류 및 제한 도달을 구분하고 자동 재시도 시 유한한 범위를 적용한다. 에러 메시지는 비밀과 응답 원문을 포함하지 않는다. 출처: 기존 FR2.8, NFR2 및 답변 Q2.

### NFR3 — 검증 가능성

인증 및 조회의 정상·오류·경계·페이지 처리와 개인정보 비노출을 합성 테스트로 검증한다. 실제 Garmin 결과는 합성 테스트와 구분하고 미실행 사항을 명시한다. 출처: [#2](https://github.com/heungtae/garmin-training-agent/issues/2), `AGENTS.md`.

## 제약과 범위 밖

- 공식 Garmin Personal API와 승인된 개인 키를 사용한다. [Garmin FAQ](https://developer.garmin.com/gc-developer-program/personal/personal-faq/)
- 제품의 영속 저장, 예약 및 전체 수집 파이프라인은 각각 #12·#15·#16에서 완성한다. 이번 조회 경계가 이를 대체했다고 주장하지 않는다. 답변 Q1.
- Garmin 기록의 수정·삭제 등 실데이터를 변경하는 검증은 수행하지 않는다. 답변 Q2의 불확실성 처리 원칙과 데이터 보호 제약에 따른다.

## 가정 및 열린 항목

- 공식 문서에 없는 제한값과 수정·삭제 감지 가능성은 확인 전까지 미확인이다. 실제 API 계약을 확인한 후 보수적인 실행 한도를 정한다.
- #2의 문서 PR·검토·머지 및 종료는 실제 증거와 완료 조건을 확인한 이후 수행한다.
