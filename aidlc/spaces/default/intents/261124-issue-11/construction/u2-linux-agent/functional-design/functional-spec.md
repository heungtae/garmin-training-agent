# U2 L01 기능 명세

**단위:** U2 `u2-linux-agent` — [단위 정의](../../../inception/units-generation/unit-of-work.md) 및 [스토리 배정](../../../inception/units-generation/unit-of-work-story-map.md). 이 명세는 [US1.1](../../../inception/user-stories/stories.md#us11-설치초기화백그라운드-시작)과 [US1.2](../../../inception/user-stories/stories.md#us12-백그라운드-중지제거데이터-보존)의 AC 12개를 모두 다룬다.

## 외부 행위

사람은 CLI로 설치·초기화, 수동 백그라운드 시작·중지, 기본 제거를 요청한다. CLI는 **이 요청에 대한 상태**와 안전한 원인/조치를 한국어로 출력한다. 시작 성공은 이번 요청에 속한 준비 신호와 같은 프로세스의 실행 관측이 모두 있을 때만 반환한다. 중지 성공은 확인한 프로세스의 정상 종료와 설치 인스턴스의 실행 부재를 재관측한 때만 반환한다. 기본 제거와 명시적 데이터 삭제는 별도 행위다.

CLI는 사람을 위한 인터페이스다. #11은 외부 API 계약, systemd 서비스/타이머 등록 또는 목적별 예약을 만들지 않는다. 로그아웃 중 실행, 부팅 자동 시작과 절전 복귀는 후속 요구다.

## 흐름

### 설치·초기화·수동 시작 (US1.1)

1. 설치 인스턴스·OS·필수 의존성·경로·권한을 확인한다. 실패하면 한국어 원인과 조치를 표시하고 유효 상태를 유지한다.
2. 초기화/설정 후보를 임시 상태에서 검증한다. 기대 개정 충돌이나 저장 실패면 이전 유효본을 유지하며 완료를 표시하지 않는다. 인증 비밀과 합성 표식은 CLI, 로그 및 생성물에서 감춘다.
3. 인스턴스 단위로 동시 요청을 직렬화하고 현재 상태를 다시 읽는다. 새 StartAttempt ID와 nonce를 연결해 시작을 요청한다.
4. 준비 신호가 해당 인스턴스·시도·nonce·프로세스에 속하는지 확인한다. 신호 이전 종료(종료 코드 0 포함), 다른/이전 프로세스 신호, 기한 내 신호 없음, 성공 반환 전 종료는 실패다.
5. 준비 신호를 받은 뒤에도 같은 프로세스가 실행 중임을 확인해야 성공을 반환한다. 이후 프로세스 종료, 재시작, 초기화 재시도는 상태 이력과 유효 자료 보존을 확인한다.
6. 중복/경합 요청은 실행 중인 단일 상태를 다시 읽는다. 같은 설치에서 중복 프로세스를 만들지 않으며, 상태가 불명확하면 성공으로 추정하지 않고 점검을 안내한다.

### 중지·기본 제거·보존 (US1.2)

1. 사람에게 현재 설치 인스턴스와 중지/제거 범위를 표시한다. 확인 응답이 변경되거나 취소되면 상태를 수정하지 않는다.
2. 시작 이력과 현재 프로세스 관측을 별도로 확인한다. 이름이 같은 프로세스는 소유 근거가 아니며 종료 대상이 될 수 없다.
3. 설치가 시작한 것으로 확인한 프로세스만 종료 요청을 보낸다. 실행 관측을 새로 얻고 정상 종료와 현재 실행 부재를 확인한다. 이미 정상 중지된 경우 반복 중지는 그 사실을 반환한다.
4. 범위 확인 뒤 대상 교체, 권한 거부, 종료 실패, 상태/소유 불명은 `BLOCKED`로 남긴다. 기본 제거를 보류하고 프로세스·설치 파일·기존 데이터를 변경하지 않는다. 현재 관측과 안전한 재확인 방법을 표시한다.
5. 시작한 적 없다는 이력과 현재 프로세스 부재를 둘 다 확인한 설치는 종료할 프로세스 없이 확인 범위의 기본 제거를 완료할 수 있다. 이력 또는 현재 상태를 확인할 수 없으면 같은 제거 요청을 보류한다.
6. 기본 제거 전후에 합성 유효 자료의 fingerprint를 대조한다. 기본 제거는 데이터 및 관련 없는 OS 등록을 지우지 않는다. 데이터 삭제는 별도 영향 목록과 별도 확인을 요구한다.
7. 동시 중지/제거 또는 중단 후 재시도는 부작용을 반복하기 전에 이력과 현재 상태를 재대조한다. 미확인 효과가 있으면 성공이나 완료를 표시하지 않는다.

## 상태 모델

### 설치 인스턴스

`UNINSTALLED → INSTALLED → INITIALIZED → REMOVING → REMOVED`.
각 전이는 필요한 선행 조건이 관측됐을 때만 확정한다. 설치/초기화 실패는 이전 상태를 보존한다. `REMOVING` 중단이나 경합은 상태를 다시 읽고 반복 실행 전에 효과를 대조한다. 모호하거나 일부만 끝난 경우 `UNKNOWN` 또는 `BLOCKED`로 남기며 `REMOVED`로 추정하지 않는다.

### 시작 시도 및 프로세스

`PENDING → READY → RUNNING`은 현재 시도에 결속된 readiness signal과 동일 프로세스 실행 관측이 모두 있을 때만 가능하다. `PENDING → EXITED_BEFORE_READY | TIMED_OUT | FOREIGN_SIGNAL | UNKNOWN`은 시작 실패이며 CLI는 성공을 반환하지 않는다. 실행 중 프로세스는 `RUNNING → STOPPING → STOPPED`로 이동하며, 마지막 전이는 정상 종료와 설치 인스턴스의 실행 부재를 모두 관측해야 한다. 실패 또는 소유 불명은 `UNKNOWN`으로 유지한다.

### 제거 요청

`PREVIEWED → CONFIRMED → IN_PROGRESS → COMPLETED` 또는 `CANCELLED | BLOCKED`다. `COMPLETED`는 정확히 확인된 범위, 현재 실행 부재, 요구된 중지 확인 및 기본 제거 후 자료 보존 결과를 만족할 때만 가능하다. 데이터 삭제는 purpose가 `DELETE_DATA`인 별도 요청에서만 가능하다.

```mermaid
stateDiagram-v2
  [*] --> Uninstalled
  Uninstalled --> Installed: supported environment
  Installed --> Initialized: valid initialization committed
  Initialized --> Starting: current start attempt created
  Starting --> Running: fresh readiness and same process observed
  Starting --> StartFailed: exit, timeout, stale or foreign signal
  Running --> Stopping: owned process and scope confirmed
  Stopping --> Stopped: normal exit and process absence observed
  Stopping --> Unknown: failure, replacement or uncertain ownership
  Initialized --> RemovalReview: removal requested
  Stopped --> RemovalReview: removal requested
  RemovalReview --> Removing: exact scope confirmed and no running process
  Installed --> Removing: never-started and current absence both confirmed
  RemovalReview --> Blocked: state, history, ownership or scope unknown
  Removing --> Removed: confirmed scope removed, data preserved
  Removing --> Blocked: interrupted or uncertain effects
```

Text alternative: start requires a current-attempt readiness signal plus liveness; stop requires verified ownership plus normal exit and absence; removal requires exact scope confirmation and no running owned process. Unknown history or effects block removal without mutation.

## 엔티티 및 규칙 요약

`entities.md` is the source of truth for InstallationInstance, StartAttempt, ProcessObservation, MaintenanceRequest and DataPreservationCheck. `rules.md` is the source of truth for BR1.1–BR1.8. Scheduling registration, logout/boot/wake execution and remote data deletion workflows are not implemented by this L01 specification.
