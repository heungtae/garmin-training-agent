# 보안 설계

## 경계와 소유 확인 (NFR1.1, NFR1.2, NFR5.4, NFR5.5)

모든 상태 변경은 설치별 잠금 안에서 수행한다. 정규화된 설치 경로와 설치 ID를 함께 확인하며, 작업 직전 대상과 소유 관계를 다시 대조한다. 프로세스 이름이나 PID 단독으로 소유를 인정하지 않는다.

설치 상태에는 process identity tuple을 보존한다: `boot_id`, PID, `/proc/<pid>/stat`의 process start time, 실행 파일 device/inode 식별, install ID, start attempt ID. 프로세스 시작 인자는 install ID와 attempt ID를 포함해 저장된 시작 의도에 결속한다. readiness receipt도 install/attempt ID, 정확한 process identity tuple, spawn 기준 deadline 내 관측 시각을 가리킨다. start success는 같은 identity가 살아 있고 유효 readiness가 관측됐다는 정보를 상태에 원자적으로 저장한 뒤에만 반환한다. CLI가 재시작된 뒤에는 저장된 identity tuple과 readiness receipt가 서로 같은 프로세스·시도에 속하는지 대조한다. stop/remove에서 설치 범위, 시도, 실행 파일, 시작 시각 또는 readiness receipt가 없거나 불일치하면 side effect를 내지 않고 `UNKNOWN/BLOCKED`로 보류한다. 같은 `boot_id`에서만 tuple을 이어서 검증한다. 그 뒤 `pidfd_open`으로 OS process handle을 얻고 저장값과 같은 PID 세대를 가리키는지 다시 확인한 후 `pidfd_send_signal`을 사용한다. 핸들 획득/재검증/신호 API 사용이 지원되지 않거나 신원 대조에 실패하면 signal을 보내지 않고 `UNKNOWN/BLOCKED`로 끝낸다. PID 재사용, 같은 이름의 외부 프로세스, executable 교체, stale 상태 및 권한 실패를 종료 대상으로 오인하지 않는다. 부팅 ID가 달라진 기록은 과거 프로세스의 소유 근거로 재사용하지 않는다.

## 비밀·자료 보호 (NFR1.1, NFR5.5, NFR5.6, NFR5.9)

비밀과 보호 보관 참조는 서로 다른 합성 표식으로 시험한다. 출력 경계는 두 종류 모두를 필터링하되, 필터링 성공을 전제로 비밀 원문을 로그에 넣지 않는다. 로그에는 safe cause/action, 축약 설치 식별자와 operation ID만 둔다. 설정·자료 파일은 사용자 전용 권한을 적용하고 임시 파일 검증 후 원자적으로 교체한다. 기본 제거는 자료 경로를 제거 대상에서 제외한다. C01 소비 검증과 보존 증거는 논리 구성요소에서 설명하고, 실제 검증 전까지 통과로 주장하지 않는다.

## 실행 권한

일반 사용자 권한만 사용한다. sudo, 서비스 관리자, systemd unit/timer, 부팅·로그아웃 자동 시작 권한은 요구하지 않는다. 실패나 권한 거부는 변경 전 보류한다.
