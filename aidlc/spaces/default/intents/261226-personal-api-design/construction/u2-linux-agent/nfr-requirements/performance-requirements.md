# U2 성능 요구사항 — Personal API 개정

## Sources

[functional-spec](../functional-design/functional-spec.md), [rules](../functional-design/rules.md), [requirements](../../../inception/requirements-analysis/requirements.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [technology-stack](../../../../../codekb/garmin-training-agent/technology-stack.md), [확인된 측정 조건](nfr-requirements-questions.md), [기존 성능 요구사항](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-requirements/performance-requirements.md). 새 상세 NFR ID는 `261226-personal-api-design`의 NFR을 상속한다. 기존 `261115-garmin-design`의 같은 번호는 다른 기준이며 위 기존 문서를 유지한다.

## 기준 환경과 측정 경계

Ubuntu 24.04, CPU 2코어, RAM 4 GiB, SSD, 합성 운동 10,000건과 계획 세션 300개다. 준비 5회 후 각각 20회 측정하여 정렬된 19번째 시간을 p95로 판정하고, 첫 실행 5회와 실패·타임아웃은 따로 보고한다. 정상 기대 시험의 실패는 p95 합격으로 가리지 않는다. 에이전트와 하위 프로세스의 동시 사용 메모리를 합산하고 별도 로컬/사설 LLM 추론 서버는 제외 사실을 밝힌다. 수치는 초기 로컬 시험 목표이며 Garmin의 처리량이나 외부 API 완료 시간 보장이 아니다.

| 상세 요구사항 | 목표와 판정 | 조건·환경 및 상태 |
|---|---|---|
| NFR2.1 | 로컬 상태·설정 조회 CLI의 프로세스 시작~종료 p95 ≤ 2초 | 기준 환경, 네트워크 없는 합성 로컬 조회; 미실행 |
| NFR2.2 | 확정된 합성 운동의 로컬 분석·산출물 확정 p95 ≤ 60초 | 기준 환경, 외부 수집·게시·LLM은 별도; 미실행 |
| NFR2.3 | 모든 관찰 구간의 에이전트·하위 프로세스 합산 RSS ≤ 1 GiB | 준비·측정·첫 실행과 두 예약 목적 중첩 포함; 미실행 |
| NFR2.4 | PC 실행 가능·실행권 확보 조건에서 예정~시작 기록 ≤ 60초 | 무부하·기준 부하·로그아웃 각 5회 모두; 중복 억제 및 절전/전원 꺼짐 별도 보고; 미실행 |
| NFR3.1 | 실행마다 측정 도구/버전, 빌드, 입력·설정, 20회 결과, 첫 실행과 실패를 남겨 목표 충족 여부를 재현 가능하게 한다 | 합성 값만 사용하고 실제 식별자·원문 금지; 문서 계획, 미실행 |

연결 10초, 일반 외부 요청 전체 30초, LLM 120초는 [신뢰성 요구사항](reliability-requirements.md)의 로컬 상한이며 네트워크·공급자의 SLA가 아니다. 로컬 collector의 별도 설정/기본값과 이 운영 목표의 차이는 실제 통합 프로필 적격성에서 검증한다.
