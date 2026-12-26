# 관측과 검증 근거

기준은 [NFR11](../../../inception/requirements-analysis/requirements.md) 및 [12개 AC](../../../inception/user-stories/stories.md)다.

- **NFR11.1 — 안전한 상태 출력:** CLI는 설치 ID의 비밀 없는 축약 식별자, 요청/시도 ID, 관측 시각, 상태 범주와 safe cause/action을 한국어로 제공한다. secret, 건강 원문 및 PID 외 소유를 추정하는 식별 텍스트를 공개 출력/로그에 복사하지 않는다.
- **NFR11.2 — 과정별 증거:** 시작 요청, readiness 수신/검증, process liveness, stop 시도/정상 종료, 제거 범위/결과, data-preservation comparison을 상호 구분하고 시간 순서로 시험할 수 있어야 한다. correlation은 설치/operation identity로 하되 비밀 nonce는 노출하지 않는다.
- **NFR11.5 — 환경별 검증 증거:** 합성·통제 시험, 실제 지원 Ubuntu에서 관측한 시험, 미실행/미검증 조건을 각각 표기한다. OS/배포판, 아키텍처, 권한, dependency/version, 명령, 결과, 관측 한계, 다음 확인을 기록한다.
- **NFR11.4 — 모호함 표기:** 실행 또는 소유 확인 불가, unknown effect, start timeout, normal-stop 미확인은 성공/실패로 위장하지 않고 `UNKNOWN/BLOCKED`와 다음 조치를 표시한다.
