# R-05 등록 입력 요구사항

## Intent Analysis

#15가 동일한 등록 시도에서 #12의 보호된 영속 등록 의도와 #14의 확정 설정 개정을 대조할 수 있도록 최소 입력과 검증 기준을 정의한다. 이 작업은 승인된 R-05 설계의 입력 경계를 문서와 합성 사례로 검증한다.

## Functional Requirements

| ID | 요구사항 | 인수 조건 | 근거 |
|---|---|---|---|
| FR1 | #12의 보호된 영속 등록 의도가 설치 인스턴스, 설정 식별자와 확정 개정, 예약 식별자와 목적에 결속됐음을 #15가 확인할 수 있어야 한다. | 동일 시도에 속하는 의도만 통과한다. 누락, 보호 여부 미확인, 다른 설치·설정·예약 또는 목적 불일치는 각각 발행을 보류한다. | [desc], 승인 설계 BR1.1·S02 |
| FR2 | #14는 해당 설정 식별자의 확정 개정을 #15가 대조할 수 있게 제공해야 한다. | 확정 개정이 현재 관측값과 일치해야 한다. 누락, 미확정, 다른 설정의 개정, 불일치 및 관측 불가는 각각 발행을 보류한다. | [desc], 승인 설계 BR1.1·S02 |
| FR3 | #15가 마지막 대조부터 완료 근거의 기록 확정까지 동일한 시도의 설치 인스턴스, 개정, 의도와 실제 timer/oneshot 결속의 일관성을 입증해야 한다. | 마지막 대조 후 확정 전에 네 입력 중 하나가 바뀌거나, 그 구간의 일관성을 입증할 수 없거나, 시도가 중단되면 해당 시도의 완료 근거는 소비자에게 보이지 않는다. 재시도는 네 입력을 모두 새로 관측한다. 실제 단위 쌍은 관리자 범위, timer가 가리키는 oneshot, 적용된 본문과 override, 등록 및 활성 상태를 대조한다. | 승인 설계 BR1.1·S01·S02·S05 |
| FR4 | 합성 검증은 입력별 판정, 근거와 후속 통합 조건을 기록해야 한다. | 정상 일치, 입력별 누락·불일치·관측 불가, 마지막 대조 후 확정 전 입력별 변경, 해당 구간의 일관성 미확인, 확정 전 중단을 각각 다룬다. 중단 뒤 한 입력을 바꾼 재시도에서는 네 입력의 새 관측과 이전 판정 미사용을 확인한다. 실제 단위의 관측 항목별 불일치 또는 미확인도 포함한다. 각 사례에 예상 판정과 추적 ID가 있다. #15 발행과 #11 제거 검증 상태는 별도로 표시한다. | [desc], 승인 설계 S01·S02·S05, 배정서 통합 순서 2–4 |

## Non-functional Requirements

| ID | 요구사항 | 인수 조건 |
|---|---|---|
| NFR1 | 검토 문서와 합성 자료는 보호된 실제 값의 노출을 방지해야 한다. | 모든 시나리오는 합성 식별자를 사용한다. 인증정보나 실제 사용자·활동 데이터가 산출물에 포함되지 않는다. |
| NFR2 | 기존 계약과 통합 순서를 보존해야 한다. | Common/C01–C08과 기존 ScheduleRegistration 상태를 유지한다. 공유 파일과 영속 형식의 수정 필요성은 통합 단계에 올리고 실제 발행 및 관리자 환경의 적격 검증은 미검증 상태로 남긴다. |

## Constraints

기준은 `f1be543cae6b74a11f106a4fddc55c5beb10bdeb`와 승인된 R-05 기능 설계다. 목적은 기존 `jobPurpose` 의미를 적용해 `COLLECTION_SYNC` 또는 `PLAN_CHECK`를 대조한다. 공유 기반 변경은 포트폴리오 통합 조정에 의존한다.

## Assumptions & Open Questions

기존 U2 단위·구성요소 정의를 사용한다. #11 기반 브랜치의 실제 설치 인스턴스 표현, #12 저장소와 #14 개정의 구체적 연결, #15 발행 경계 구현은 통합 단계에서 확인한다. 이번 인수 판정에는 이들의 실제 가용성을 가정하지 않는다.

## Out of Scope

공유 기반 구현, 제품 영속 형식이나 API 변경, 실제 timer/oneshot 조작, #15 실제 근거 발행, #11 제거·실행 보존 검증과 Ubuntu 관리자 환경 변경.

## Sources

- [desc] Initial description: Define and verify the minimum #12 protected registration intent and #14 committed configuration revision inputs, failure cases and integration boundaries. Keep implementation touching shared foundation files deferred until integration coordination.
- [scope] Workflow-selected scope: r05-registration-inputs.
- 감독자 배정서의 통합 순서 및 승인된 `261201-r05-registration-design` U2 기능 설계의 BR1.1, BR2.1, S01, S02, S05, S07.
