# R-05 검증 준비 타당성

## 평가

[승인된 검증 의도](../intent-capture/intent-statement.md)에 따라 시나리오와 증거 기준을 문서화할 수 있다. 현재 세션에서 관리자 자격은 확인되지 않았으며, 실제 등록 및 제거 검증은 후속 실행으로 남는다.

## 읽기 전용 확인 결과

| 명령 | 관찰 결과 |
|---|---|
| `cat /etc/os-release` | Ubuntu 26.04.1 LTS |
| `ps -p 1 -o comm=` | PID 1은 systemd |
| `systemctl --version` | systemd 259 (259.9-0ubuntu0.1) |
| `systemctl is-system-running` | `degraded`, 종료 코드 1 |
| `id -u` | 유효 UID 1000 |
| `sudo -n -l` | `sudo: interactive authentication is required`, 종료 코드 1 |

`sudo` 결과는 현재 세션에서 비대화형 권한 조회에 실패했다는 증거다. 대화형 인증 뒤의 허용 명령과 권한은 미확인이다. systemd의 저하 원인과 R-05 영향도는 미확인이다.

## 후속 실행 조건

- 운영자가 승인한 격리 Ubuntu 환경에서 시험 계정의 관리자 권한과 systemd 상태를 확인한다.
- #15가 발행한 소유 근거를 설치 인스턴스, 확정 설정 개정, 보호된 등록 의도, 관찰한 timer/oneshot과 대조한다. 독립 검토로 근거를 확인한 뒤 #11을 시험한다.
- #11의 확인 범위 불일치 및 일부 소유 미확인 시 전체 무변경, 신규·대기 기동 차단, 기존 실행 및 데이터 보존은 실환경 전후 증거로 판정한다.
