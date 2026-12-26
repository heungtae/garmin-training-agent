# Garmin #11 R-05 등록 소유권과 작업 범위

## 승인 근거

- 승인 개정 `924706f7f24a5b81627afcef88c9c728062fd7ef`의 F01 §4–5는 유효 설정 개정 확정 후 목적별 등록 결과를 확인하고, MaintenanceRequest에서 확인한 범위의 신규 예약 실행을 중단하며 진행 중 작업과 미확인 효과를 보존하도록 규정합니다. 데이터 삭제에는 별도 범위 확인과 소유자 결과가 필요합니다. [F01 원문, 25–33행](https://github.com/heungtae/garmin-training-agent/blob/924706f7f24a5b81627afcef88c9c728062fd7ef/aidlc/spaces/default/intents/261115-garmin-design/construction/u2-linux-agent/functional-design/functional-spec.md#L25-L33)
- 같은 개정의 U2-L02는 OperationControl이 고정 timer·oneshot과 설치 조건을 소유하며, 검증된 후보 → 로컬 개정·등록 의도 → 고정 OS 단위 갱신 → 실제 등록·내용 대조 → 결과 확정 순서를 따르도록 규정합니다. [U2-L02 원문, 41–48행](https://github.com/heungtae/garmin-training-agent/blob/924706f7f24a5b81627afcef88c9c728062fd7ef/aidlc/spaces/default/intents/261115-garmin-design/construction/u2-linux-agent/nfr-design/logical-components.md#L41-L48)
- U2-L01은 OperationControl에 RuntimeConfiguration, ScheduleRegistration, ExecutionRecord, MaintenanceRequest와 CLI·시스템 타이머 경계를 배정합니다. #11의 승인 단위는 L01의 설치·제거 기반과 확인된 신규 실행 범위 차단을 포함하며, AC1.2.1은 다른 등록, 진행 중 작업, 미확인 효과와 기존 자료의 보존도 요구합니다. [U2-L01 원문, 8–15행](https://github.com/heungtae/garmin-training-agent/blob/924706f7f24a5b81627afcef88c9c728062fd7ef/aidlc/spaces/default/intents/261115-garmin-design/construction/u2-linux-agent/nfr-design/logical-components.md#L8-L15) · [#11 작업 단위](../../../inception/units-generation/unit-of-work.md) · [AC1.2.1](../../../inception/user-stories/stories.md)

현재 L01 설치기는 실행 파일과 설치 인스턴스를 만들며 등록 의도나 systemd 단위를 발행하지 않습니다. 고정 이름·경로만으로 기존 등록의 소유권을 입증할 수 없습니다. 현 CLI는 등록이 있으면 제거를 보류합니다. 독립 검토는 **NOT-READY**이며 R-05와 문서 불일치 R-06은 열려 있습니다. FR1.1·AC1.2.1의 신규 예약 중단은 미충족입니다. Ubuntu 관리자 설치·등록 중단·제거와 운영 CLI 경합은 미검증입니다. [독립 리뷰](reviews/review-02.md)

## Q1. R-05에서 제거할 예약의 설치 소유권을 어떤 근거로 입증하고, 그 근거를 만드는 작업을 어디에 배정할까요?

A. 승인된 등록 흐름의 선행 구현에 소유 근거 발행을 배정하고, #11은 해당 근거가 검증될 때까지 차단한다.
   - 등록을 만든 OperationControl 경로가 설치 인스턴스와 실제 등록의 출처를 증명합니다. 기존 설계와 인수 조건을 유지합니다. 선행 담당과 검증 근거가 확보되기 전까지 FR1.1·AC1.2.1은 미충족이며 #11은 차단됩니다. 기존 설계에 근거 형식이나 판정 규칙이 부족하면 해당 선행 작업의 설계 보완을 승인해야 합니다.
B. #11에 보호된 설치별 등록 근거의 발행과 검증을 포함하도록 설계와 작업 범위를 개정한다.
   - #11의 OperationControl이 등록을 만든 설치 인스턴스와 승인된 유효 구성에 결합된 보호 근거를 발행합니다. 검증 가능한 자체 등록만 중단하며 나머지는 보류합니다. **L01 작업 범위 및 로컬 등록 소유 설계 개정이 필요합니다.** 공유 계약은 유지하는 안이며 경계를 넘어 자료 형식을 교환할 경우 별도 계약 변경 승인이 필요합니다. FR1.1·AC1.2.1은 구현·독립 검토·실환경 검증 뒤 판정합니다.
C. #11을 소유 불명 등록을 보존하는 설치·제거 기반으로 한정하고, 등록 중단 인수 조건을 명시적으로 후속 작업에 이관한다.
   - L01에서 기존 등록을 인수하지 않습니다. 후속 OperationControl 등록 작업에 소유 증거 발행, 확인된 신규 실행 중단, 실환경 검증을 배정합니다. **#11의 승인 범위와 인수 기준 개정이 필요합니다.** 원 FR1.1·AC1.2.1의 예약 중단 조건은 후속 증거가 나올 때까지 미충족이며 이 선택만으로 NOT-READY나 PR 준비 상태가 바뀌지 않습니다.
X. Other (please specify)

[Answer]: A
