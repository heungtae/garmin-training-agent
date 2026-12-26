# L01 관측 계획

[관측 설계](../nfr-design/observability-design.md)와 [보안 설계](../nfr-design/security-design.md)를 로컬 CLI 결과 및 합성 시험 증거로 적용한다. 원격 수집기, 대시보드, 알림 또는 호스트 서비스 관리자는 추가하지 않는다.

| Metrics & KPIs | Source | Threshold | Why it matters |
|---|---|---|---|
| 시작 readiness 기한 | 시작 시도 및 process observation | spawn 확인 후 30초 안에 현재 시도 readiness; 성공 반환 전 동일 프로세스 생존 | 시간 초과와 종료 경합을 성공으로 오인하지 않음 |
| 프로세스 소유 확인 | boot ID, PID/start time, executable identity와 OS process handle 재대조 | 불일치·미관측 시 `UNKNOWN/BLOCKED` 및 side effect 0 | PID 재사용 등 잘못된 프로세스 signal 방지 |
| 자료 보존 대조 | 합성 유효 자료의 전후 fingerprint | 확인하지 못하면 완료를 주장하지 않음 | 기본 제거 자료 보존 확인 |
| 환경별 검증 기록 | CI/수동 검증 결과 | 합성/실제 Ubuntu/미검증 구분 필수 | 검증 범위와 한계를 분명히 표시 |

## Alerts

| Alert | Condition | Severity | Routes to |
|---|---|---|---|
| 외부 alert service 없음 | 로컬 명령에서 timeout, 소유 불명, 미확인 상태 또는 실패 표시 | 해당 작업 결과에 기록 | CLI 사용자에게 한국어 원인과 안전한 조치 |

## SLIs / SLOs

| SLI | SLO target | Measurement window |
|---|---|---|
| 시작 준비 성공 판정 | confirmed spawn + 30초, current attempt readiness 및 같은 프로세스 live check 필요 | 각 시작 시도 |
| stop/remove 성공 판정 | 정상 종료·부재 및 범위/자료 보존 확인. 확인 불가 시 성공 처리 금지 | 각 stop/remove 작업 |

## Logs & Tracing

구조화된 로컬 결과는 install ID, operation ID, attempt ID, 사건 종류, 시각과 결과 범주만 담는다. secret, protected-reference token, 건강 원문과 개인정보는 출력하지 않는다. 합성 시험, 실제 지원 Ubuntu 관측, 미검증 조건을 구별해 기록한다. process manager registration을 관측하거나 검사하지 않는다.
