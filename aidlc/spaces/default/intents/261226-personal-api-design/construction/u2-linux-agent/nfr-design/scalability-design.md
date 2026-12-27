# U2 용량·동시성 설계 — Personal API 개정

## Sources

[scalability-requirements](../nfr-requirements/scalability-requirements.md), [performance-requirements](../nfr-requirements/performance-requirements.md), [functional-spec](../functional-design/functional-spec.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [기존 용량 설계](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/scalability-design.md). 현재 intent의 NFR 번호를 사용한다.

## 한 PC의 유한 처리

**NFR2.5:** 하나의 개인 계정과 PC를 기준으로, 페이지·상세·분할 파일마다 유한 자원 예산과 작업 상태를 둔다. 응답 순서 변경이나 빈 페이지를 원천 완전성으로 판단하지 않고, 중복 관측과 상세 실패는 표시하며 결과를 조용히 잘라내지 않는다. 동일 활동의 여러 실행 관측 식별 모델 충돌은 앞 단계에서 수용된 미해결 위험이며 이 설계가 해결했다고 주장하지 않는다.

**NFR2.6:** 각 예약 목적별 실행권은 하나다. 겹친 동일 목적은 최대 5초 대기 후 실패·상태 표시하며 확정 데이터와 원격 효과를 임의 중복 생성하지 않는다. 두 목적의 공통 로컬 자원은 각각의 예산과 공유 상한을 적용한다.

**NFR2.7, NFR3.3:** 응답·JSON 깊이·입출력·큐·대기·호출에 양의 유한 프로필을 둔다. 일부 값은 미정이며 정해지기 전 기능을 활성화하지 않는다. 기록에는 합성 처리 건수·기간의 불완전성·실패·시간·메모리·프로필 버전만 담는다. 수평 확장·샤딩·무제한 큐는 도입하지 않는다.

| 검증 조건 | 기대 결과 | 환경·상태 |
|---|---|---|
| 기준 부하 10,000 활동·300 세션에 중복·순서 변경·부분 응답 | 누락/부분 상태 표시, 무음 잘림·중복 효과 0 | 격리 합성 대역; 미실행 |
| 동시 예약 및 각 한도 직전/같음/초과 | 동일 목적 실행권 1개, 5초 초과 종료; 한도 초과 RESOURCE_LIMIT | 합성 시간/프로세스; 미실행 |
