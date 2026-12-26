# 관측 설계

구조화 이벤트는 install ID, operation ID, 시도 ID, 사건 종류, 단조 경과시간 및 결과 범주를 가진다 (NFR11.1, NFR11.2). secret nonce, 인증정보, 건강 원문은 기록하지 않는다. 이벤트 순서는 요청, spawn 관측, readiness 검증, 생존 검사, stop 요청/정상 종료, 제거 결과, 자료 보존 대조를 구분한다.

사용자 출력은 한국어 safe cause/action 및 `UNKNOWN/BLOCKED`를 제공한다 (NFR11.4). readiness timeout, 성공 전 종료, 상태 재대조 실패, 소유 불명과 권한 거부를 구별한다. 검증 보고서는 합성 통제, 실제 지원 Ubuntu, 미검증 상태를 구별하고 OS/배포판, 아키텍처, 권한, 버전, 명령, 결과, 한계를 기록한다 (NFR11.5). 30초 기한의 기준 시각과 경계 결과를 함께 보존한다 (NFR11.3).
