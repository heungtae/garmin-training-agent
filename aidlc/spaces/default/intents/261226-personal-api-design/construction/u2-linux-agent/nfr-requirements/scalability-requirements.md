# U2 부하·용량 요구사항 — Personal API 개정

## Sources

[functional-spec](../functional-design/functional-spec.md), [rules](../functional-design/rules.md), [requirements](../../../inception/requirements-analysis/requirements.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [technology-stack](../../../../../codekb/garmin-training-agent/technology-stack.md), [기존 부하 요구사항](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-requirements/scalability-requirements.md). 상세 ID는 새 intent 기준이다.

## 단일 사용자와 기준 부하

한 PC·한 사용자, 합성 운동 10,000건과 계획 세션 300개를 기준 부하로 한다. 이는 제품 최대 용량·사용자 수·Garmin 페이지 크기 보장이 아니다. 기존 승인된 두 예약 목적 및 독립 실행 경계를 보존한다.

| 상세 요구사항 | 시험과 합격 기준 | 상태 |
|---|---|---|
| NFR2.5 | 기준 부하에서 빈 목록·중복·순서 변화·분할·부분 응답을 투입하면 조용한 잘림·중복 효과·부분 완료의 완전 승격 0건; 각 범위를 상태로 보존 | 합성 부하, 미실행 |
| NFR2.6 | 두 예약 목적이 겹칠 때 같은 목적의 실행권은 하나이며 5초 초과 대기는 종료·상태 표시. 기존 확정 자료 손실과 논리 중복 효과 0건 | 합성 동시 실행·강제 중단, 미실행 |
| NFR2.7 | 입력/출력 바이트·깊이·큐·요청 및 대기에는 유한 실행 프로필을 둔다. 해당 한도 직전/동일/초과에서 결과 또는 명시적 RESOURCE_LIMIT, 무제한 할당과 무음 잘림 0건 | 실제 한도값 선정 후 경계 시험; 일부 값 미정·미실행 |
| NFR3.3 | 처리 용량 관측은 입력 건수·불완전 범위·실패·시간·메모리와 프로필 버전을 함께 기록하되 실제 활동 원문은 제외한다 | 합성 부하 기록, 미실행 |

디스크 부족·한도 도달은 성공이 아니라 미완료·오류로 남긴다. 기존 확정 자료와 승인 상태를 보존하고 보존 기간 미설정을 자동 삭제 동의로 취급하지 않는다. 다중 사용자·수평 확장·클라우드 이전은 범위에 없다.
