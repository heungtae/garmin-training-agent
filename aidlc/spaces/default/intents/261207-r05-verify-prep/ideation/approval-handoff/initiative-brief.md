# R-05 독립 검증 준비 인계

## 목적과 책임

#15 등록과 #11 제거의 인수 판단에 필요한 증거와 판정 기준을 준비한다. 포트폴리오 감독자는 준비 결과와 차단 사유를 받고, 운영자는 후속 실환경 증거로 인수 여부를 결정한다. [검증 의도](../intent-capture/intent-statement.md) · [이해관계자 기록](../intent-capture/stakeholder-map.md)

## 인계 범위

시나리오 V-01~V-05에는 #15 소유 근거 발행·대조, #11 확인 범위 불일치 및 일부 소유 미확인 시 전체 무변경, 신규·대기 예약 기동 차단, 기존 실행·데이터 보존의 선행 조건과 증거 및 판정 기준이 있다. 모두 실행 전이다. 제품 구현, 공유 계약과 호스트 설정 변경, 실제 등록과 제거는 이번 인계 범위 밖이다. [범위 정의](../scope-definition/scope-document.md) · [시나리오 백로그](../scope-definition/intent-backlog.md)

## 확인 결과와 미확인 조건

읽기 전용 확인에서 Ubuntu 26.04.1 LTS, PID 1 systemd, systemd 259 및 `degraded` 상태를 관찰했다. `sudo -n -l`은 대화형 인증을 요구했다. 관리자 자격과 저하 원인 및 R-05 영향은 미확인이다. [타당성 평가](../feasibility/feasibility-assessment.md) · [제약 등록부](../feasibility/constraint-register.md) · [RAID 로그](../feasibility/raid-log.md)

## 진행 권고

읽기 전용 준비 범위에서 저장소 기준과 설계·검증 항목을 대조하는 다음 단계로 진행한다. 실제 실행은 운영자 승인 격리 Ubuntu 환경, 확인된 관리자 자격 및 systemd 초기 상태 평가를 확보한 뒤 진행한다. #15의 발행 증거를 설치 인스턴스, #12 보호된 등록 의도, #14 확정 설정 개정 및 실제 timer/oneshot과 독립 대조한 뒤 #11을 시험한다. 실환경 증거가 누락된 사례는 인수 판정을 보류한다.
