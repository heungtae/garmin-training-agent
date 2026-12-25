# R-05 작업 단위

| Unit ID | Directory | Kind | 배포 모델 | 상대 복잡도 |
|---|---|---|---|---|
| U2 | u2-linux-agent | service | 기존 U2 Linux Agent에 내장 | M |

U2 OperationControl이 #15 등록 소유 근거의 발행과 #11 제거 사전 검증을 함께 소유한다. 이번 의도는 발행·검증 규칙, 승인 설계 추적, 합성 사례 및 통합 순서안 문서를 제공한다. 제품 구현 및 배포는 별도 범위다.

- #15 경로는 설치 인스턴스, #14 확정 설정 개정, #12 보호된 영속 등록 의도, 실제 systemd timer와 대응 oneshot의 내용 및 관측 상태를 연결한다.
- #11 경로는 선택 범위의 소유가 모두 확인된 경우에만 신규 예약 시작을 중단하도록 설계한다. 선택 두 건 중 하나라도 미확인이면 두 건 모두 변경하지 않고 각각의 판정과 전체 보류 사유를 표시한다. 선택 밖 예약, 진행 중 작업 및 기존 데이터를 보존한다.
- 기존 U2 엔티티 식별자 `configurationId`, `scheduleId`, `maintenanceRequestId`를 유지한다. 예약의 `configurationId`로 구성 엔티티를 참조하고, `configurationRevision`은 적용 개정을 대조하는 별도 속성으로 취급한다. 도메인 검토 R-01의 지적 사항을 후속 계약·기능 설계에서 검증한다.
- 실제 등록 근거, 독립 검토, Ubuntu 관리자 환경 확인 전까지 #11은 차단 상태다. 합성 결과는 준비 증거로 사용한다. 공유 계약 변경이 필요하면 포트폴리오 승인에 올린다.

## Sources

- [구성 요소](../domain-design/components.md) 및 [도메인 결정](../domain-design/decisions.md)
- [승인 요구사항](../requirements-analysis/requirements.md) FR1~FR4, NFR1~NFR2
- [분해 계획 승인](units-generation-questions.md)
- [기존 U2 엔티티](../../../261115-garmin-design/construction/u2-linux-agent/functional-design/entities.md)
