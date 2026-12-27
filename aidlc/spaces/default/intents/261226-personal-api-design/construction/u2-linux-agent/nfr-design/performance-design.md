# U2 성능 설계 — Personal API 개정

## Sources

[performance-requirements](../nfr-requirements/performance-requirements.md), [reliability-requirements](../nfr-requirements/reliability-requirements.md), [functional-spec](../functional-design/functional-spec.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [기존 성능 설계](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/performance-design.md). 이번 intent의 NFR ID이며 기존 intent의 같은 번호와 다르다. 미변경 기존 성능 설계를 유지하고 아래는 Garmin 변경 경계에 대한 개정이다.

## 경로와 예산

- **NFR2.1:** 로컬 조회 CLI는 원격 호출을 동기 경로에 넣지 않고 로컬 확정 상태만 읽는다. 조회 시작~종료 p95 목표는 2초다. 원격 상태는 마지막 확인 시점과 미확인을 따로 표시한다.
- **NFR2.2:** 확정된 로컬 합성 자료의 분석·결과 확정 경로를 원천 수집·원격 게시·LLM과 격리한다. p95 60초 목표, 중간 실패는 성능 성공 표본으로 간주하지 않는다.
- **NFR2.3, NFR2.7:** 페이지 및 응답별 유한 바이트·전체 응답 예산을 적용하고 청크 단위로 처리한다. 런타임과 자식 프로세스의 합산 RSS는 1 GiB 이하 목표다. 한도 미설정 기능은 활성화하지 않고 초과 시 RESOURCE_LIMIT과 보존된 상태를 출력한다. 미커밋 수집 경계의 한도 값이 전체 통합 프로필의 충족을 뜻하지 않는다.
- **NFR2.4, NFR2.6:** 별도 예약 목적을 유지하고 동일 목적 실행권을 5초까지만 대기한다. PC 실행 가능·비절전·실행권 확보 시 예정~시작 60초 이하를 목표로 한다. 전원 꺼짐·잠자기·권한 부재는 별도 보고한다.
- 일반 외부 요청 30초·연결 10초·LLM 120초, 총 실행 및 호출 예산은 로컬 상한이다. 더 엄격한 제공자 대기 지시와 남은 예산이 우선한다. 캐시를 원천 완전성, 정책 최신성 또는 승인 유효성의 증거로 사용하지 않는다. CDN·외부 캐시·상시 확장 서비스는 필요하지 않다.

## 검증 계획

| 검증 | 조건·입력 | 기대 결과 | 환경·상태 |
|---|---|---|---|
| NFR2.1~2.2, NFR3.1 | 합성 운동 10,000건·세션 300개, 준비 5회 뒤 측정 20회 및 별도 첫 실행 5회 | 정렬 19번째 p95 조회 ≤2초, 분석 ≤60초; 실패·타임아웃 별도 기록 | Ubuntu 24.04, 2코어·4 GiB·SSD, 네트워크 제외; 미실행 |
| NFR2.3~2.4 | 두 예약 목적 중첩, 정상·기준 부하·로그아웃 각 5회 | 동시 RSS ≤1 GiB, 조건 충족 시 시작 ≤60초; 관측 공백 시 미검증 | 동일 합성 환경; 미실행 |

측정 도구·버전, 빌드, 환경, 입력·프로필, 모든 표본 및 실패를 비식별 증거로 기록한다. 목표 미측정은 지원 완료가 아니다.
