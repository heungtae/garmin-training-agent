# U2 논리 컴포넌트와 장애 범위

## Sources

[performance-requirements](../nfr-requirements/performance-requirements.md), [security-requirements](../nfr-requirements/security-requirements.md), [scalability-requirements](../nfr-requirements/scalability-requirements.md), [reliability-requirements](../nfr-requirements/reliability-requirements.md), [observability-requirements](../nfr-requirements/observability-requirements.md), [tech-stack-decisions](../nfr-requirements/tech-stack-decisions.md), [functional-spec](../functional-design/functional-spec.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [기존 컴포넌트 설계](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/logical-components.md).

| 논리 경계 | 소유·자원 | 실패 범위와 처리 |
|---|---|---|
| OperationControl | 일반 사용자 실행·예약·목적별 실행권·예산 | 중복 목적 억제, 예산·미완료 상태 보존 |
| DataAccessPolicy | 보호된 참조·목적별 동의·현재성 | 불명·철회 시 관련 신규 전송 차단 |
| ActivityCollection | Garmin 인증·유형·목록·상세 및 제한된 응답 | 인증/페이지 실패·리비전 불능을 구분하고 미확인 원천을 보존 |
| AnalysisPublication | 로컬 확정, Drive와 GitHub의 독립 게시 상태 | 각 저장 대상의 UNKNOWN·충돌 격리, 기존 유효본 보존 |
| PlanAdmission·PlanEvaluation·CalendarDelivery | 승인 검증·평가·허용된 일정 효과 | 승인/안전 불능 시 관련 자동화 차단, 원본 및 다른 대상 보존 |

한 PC와 한 사용자의 Rust 설치형 프로그램이며 각 경계는 내부 모듈이다. 공유 로컬 저장소와 프로세스 자원은 공통 장애 범위이며 서비스별 독립 원격 성공을 보장하지 않는다. 새 클라우드·분산 서비스·원격 직접 실행은 전제하지 않는다. 실행 자격·보안 저장 수단, 기존 수집 코드의 CLI/원격 게시 연결 및 실제 외부 적격성은 검증 전이다. 기존 U2 기능 설계의 시간대 경계, 반복 관측 식별 및 전체 Swagger 분류 지적은 미해결로 유지한다.

## 자동 열거 외의 상세 요구사항

자동 추적성 열거는 이 단계에서 성능·보안·규모·신뢰성 입력의 22개 항목을 열거했다. 관측 및 기술 선택 입력의 다음 항목도 별도로 대조하며, 22개 자동 통과를 전체 증거가 실행되었다는 뜻으로 표시하지 않는다.

| 요구사항 | 설계 연결 | 검증 상태 |
|---|---|---|
| NFR1.6 | [관측](observability-design.md)의 로그·진단 비밀 제외 | 합성 검증 미실행 |
| NFR1.7 | [보안](security-design.md)의 보호된 참조와 인증 헤더 경계 | 저장 수단 적격성 미검증 |
| NFR2.14~2.15 | [관측](observability-design.md)의 단계·대상 상태 및 예산 알림 | 합성 상태 표시 미실행 |
| NFR2.16 | 위 한 사용자·설치형 논리 경계 및 버전된 계약 | 실제 제품 연결 미검증 |
| NFR2.17 | [복구](reliability-design.md)의 로컬 확정과 대상별 대조 | 저장/복구 시험 미실행 |
| NFR3.5~3.6 | [관측](observability-design.md)의 증거 필드·실행 환경·도구 버전 | 실제 외부 적격성 미검증 |
