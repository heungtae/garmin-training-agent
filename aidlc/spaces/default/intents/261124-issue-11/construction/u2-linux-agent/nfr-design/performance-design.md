# 성능 설계

이 설계는 [성능 요구사항](../nfr-requirements/performance-requirements.md), [보안 요구사항](../nfr-requirements/security-requirements.md), [규모 요구사항](../nfr-requirements/scalability-requirements.md), [복구 요구사항](../nfr-requirements/reliability-requirements.md), [관측 요구사항](../nfr-requirements/observability-requirements.md), [기술 기준](../nfr-requirements/tech-stack-decisions.md), [기능 명세](../functional-design/functional-spec.md)에서 정한 범위와 경계를 따른다.

## 시작 준비 기한

`StartAttempt` 생성 뒤 확인된 프로세스 spawn 시각을 단조 시계 기준점으로 저장한다. 이 기준점에서 30초 안에 같은 설치·시도·프로세스에 결속된 readiness를 받아야 하며, CLI는 성공 반환 직전에 같은 프로세스의 생존을 다시 확인한다. timeout, 잘못된 시도 신호, 또는 성공 반환 전에 관측된 종료는 실패로 확정한다. 종료 관측은 readiness와 경합할 때 우선한다. 구현은 벽시계 변경의 영향을 받지 않도록 단조 시계를 쓴다.

## 측정과 제한

초기화·설치·중지·제거에 승인된 응답 목표는 없다. 별도 목표를 추정하지 않고, 단계별 경과시간과 환경을 측정해 제시한다. 수동 시작의 30초 기준은 사용자 설정으로 바꾸지 않는다. 다른 인스턴스와 후속 예약은 대상이 아니다.

## 증거

시각은 요청 ID와 시도 ID에 결속하고 secret nonce는 로그에 기록하지 않는다. 테스트 결과는 합성 통제 시험과 실제 Ubuntu 관측을 구분하며 OS, CPU 아키텍처, 권한, dependency 버전, 준비 상태와 관측 한계를 함께 남긴다.
