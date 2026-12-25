# R-05 위험과 순서 근거

기존 단일 U2 작업 단위 내에서 위험이 큰 경계부터 규칙을 명세한다. 검증 없이 제거를 시작하면 선택 범위 밖이나 소유 미확인 예약을 건드릴 수 있다. 실제 등록 근거와 제거 요청 범위가 확인되는 흐름을 문서에서 먼저 검토한다.

| 위험 | 기능 설계 및 합성 검증에 넘길 조치 |
|---|---|
| 계약 검토 R-01 Major | `maintenanceRequestId`에 연결된 기존 `UNINSTALL` 요청의 `affectedObjectRefs`와 동일 범위의 `confirmedImpact`에서 대상 도출. 확인 누락·영향 확대는 변경 없이 보류. 예약별 판정과 전체 사유를 해당 요청에 연결. |
| 계약 검토 R-02 Minor | `schedulePurpose` 의미를 기존 `jobPurpose`에 연결. `COLLECTION_SYNC`와 `PLAN_CHECK`는 각각 대조하고 목적 불일치는 무변경 보류. |
| 도메인 검토 R-01 Major | `configurationId`, `scheduleId`, `maintenanceRequestId`와 예약의 구성 참조를 유지. `configurationRevision`은 별도 개정 대조. |
| 변경 전후 관측 공백 | 발행 및 검증 중단·실패, 검증 직후 변경, 변경 시도 이후 미확인 결과를 구별. 확인되지 않은 성공을 기록하지 않는다. |
| 검증 환경 | 기존 U1 C01·C03 형식 검증 하위 사례 두 건은 환경 의존성 누락으로 실패했다. R-05는 실제 등록 경로와 Ubuntu 관리자 검증이 아직 없다. |

계약 검토 의견의 위험 수용은 이 단계의 진행 승인으로 기록됐다. 위 조치는 기능 설계에서 확인할 항목이며 #11 차단 조건은 유지한다.
