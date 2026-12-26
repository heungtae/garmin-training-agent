# U2 L01 기능 명세

[단위](../../../inception/units-generation/unit-of-work.md), [배정](../../../inception/units-generation/unit-of-work-story-map.md), [스토리](../../../inception/user-stories/stories.md)의 US1.1과 US1.2, [요구사항](../../../inception/requirements-analysis/requirements.md), [컴포넌트](../../../inception/domain-design/components.md), [계약](../../../inception/contract-design/contract-summary.md)에 따른다. 아래 순서의 원문은 [승인 F01](../../../../261115-garmin-design/construction/u2-linux-agent/functional-design/functional-spec.md)이다.

1. 지원 환경과 필요한 권한·의존성·경로를 확인한다. 지원 밖 및 권한 부족에는 한국어로 원인과 조치를 제공한다.
2. 설정 후보를 초기화하고 검증한다. 기대 개정 충돌 또는 저장 실패 시 기존 유효본을 보존하고 재시도 가능한 상태를 명시한다. 비밀 값은 출력하지 않는다.
3. 설치된 CLI 실행 성공과 목적별 예약 등록 관측을 각각 표시한다. 유효 설정과 등록을 대조할 수 있을 때만 READY다. 실제 상태가 어긋나면 보존 후 재대조한다.
4. 제거 전 MaintenanceRequest에 영향 범위를 고정하고 사용자에게 표시한다. 취소 또는 확인 범위 불일치 시 기존 상태를 유지한다. 진행 시 해당 범위의 새 실행을 차단하고 진행 중 작업과 미확인 효과 및 기존 자료를 보존한다.
5. 데이터 삭제는 별도 영향 확인과 자료 소유자 결과를 요구한다. 관련 없는 등록·자료에는 작동하지 않으며, 재시도는 기존 결과를 대조해 중복 등록·중복 제거 효과를 피한다.

유효 설정과 등록 관측을 전제로 INITIALIZED → READY가 가능하다. 확인된 제거는 REMOVING → REMOVED로 진행한다. 실패나 관측 불일치는 정상 완료로 처리하지 않는다.

```mermaid
flowchart LR
  RuntimeConfiguration --> ScheduleRegistration
  ScheduleRegistration --> ExecutionRecord
  MaintenanceRequest --> ScheduleRegistration
```

텍스트 대체: RuntimeConfiguration을 근거로 ScheduleRegistration을 대조한다. ScheduleRegistration은 ExecutionRecord의 실행 근거다. MaintenanceRequest는 등록에 대한 확인된 제거 범위를 제공한다.

규칙 요약은 [업무 규칙](rules.md)에, 소유 데이터는 [엔티티](entities.md)에 있다. 사용자 시나리오는 승인 U2-S01~S03의 L01 관련 조건에 연결한다. 깨끗한 환경에서의 빌드·의존성 호환·재시도 및 실제 예약 상태를 검증 환경별로 기록한다.
