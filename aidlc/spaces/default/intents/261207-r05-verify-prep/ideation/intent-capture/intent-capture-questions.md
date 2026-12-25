# R-05 독립 검증 준비 확인

## Sources

- [desc] Initial description: "Prepare independent verification scenarios and assess current Ubuntu administrator qualification availability using read-only checks. Do not change services or host configuration. Record what requires later live execution."
- [scope] Workflow-selected scope: `bugfix`.

## Q1. [포트폴리오 감독] 검증 준비의 완료 기준

#15 등록과 #11 제거의 인수 판단에 사용할 검증 준비 결과를 어떤 수준으로 남길까요?

A. 시나리오별 선행 조건, 관찰할 증거, 통과·실패 기준과 현 세션의 Ubuntu 관리자 접근 확인 결과를 남긴다. 실제 관리자 실행이 필요한 항목은 후속 검증으로 기록한다.
B. 핵심 위험과 필요한 증거 목록을 먼저 남기고 상세 시나리오는 후속 작업으로 둔다.
C. Not yet defined
X. Other (please specify)

[Answer]: A

## Q2. [포트폴리오 감독] 결과 수신과 인수 판정

R-05 독립 검증 결과를 누가 받아 검토하며, 실제 실행 이후 인수 여부는 누가 결정하나요?

A. 포트폴리오 감독자가 준비 결과와 차단 사유를 받고, 운영자가 실제 증거를 검토해 인수 여부를 결정한다.
B. 포트폴리오 감독자가 준비 결과를 받고, 실제 실행 및 인수 책임자는 후속 배정에서 확인한다.
C. Not identified
X. Other (please specify)

[Answer]: A

## Q3. [포트폴리오 감독] 준비 범위와 보고 시점

제품과 호스트 변경을 제외하는 이번 작업에서 미확인 환경과 후속 실행 조건을 언제 공유할까요?

A. 승인 요청과 차단 사유를 발견 시 알리고, 읽기 전용 점검 및 시나리오 결과는 단계별로 보고한다. 실제 기동·제거 검증은 이후 실행 조건으로 남긴다.
B. 승인 요청과 차단 사유를 발견 시 알리고, 읽기 전용 점검 및 시나리오 결과는 최종 제출에 모은다. 실제 기동·제거 검증은 이후 실행 조건으로 남긴다.
C. Not yet defined
X. Other (please specify)

[Answer]: B
