# 논리 구성요소

| 구성요소 | 책임 | 신뢰 경계 |
|---|---|---|
| CLI | 사람 요청 파싱, 한국어 응답, 안전한 종료 코드 | 입력을 검증되지 않은 값으로 취급 |
| InstallationStore | 설치별 상태, 잠금, 원자 상태 갱신, 제거 범위, process identity tuple 및 readiness receipt | 정규화 경로/install ID, boot ID, PID/start time, executable device/inode, attempt ID와 같은 identity를 가리키는 readiness receipt 보존 |
| ProcessController | spawn, readiness 수신, 생존·소유 재검증, 정상 종료 확인 | CLI 재시작 뒤 저장된 identity/receipt 대조, pidfd 재획득·동일 PID 세대 확인 후 pidfd 기반 종료; 불일치/관측 실패는 무변경 차단 |
| DataPreservationCheck | 기본 제거 전후 합성 자료 비교 | 자료는 기본 제거의 쓰기/삭제 범위 밖 |
| SafeDiagnostics | 이벤트·오류 원인/조치 출력 | secret 및 건강 원문 배제 |
| ContractConsumer | C01 1.0.0과 고정 로컬 참조/digest 검증 | U1 소유 계약 파일은 읽기 전용 |

모든 상태 변경은 InstallationStore의 설치별 조정 아래에서 실행한다. ProcessController가 ownership을 증명하지 못하면 stop/remove에 실패 폐쇄한다. 서비스 관리자, systemd, scheduler, 외부 API 구성요소는 없다. C01 파일 보존 검사와 U2 런타임 소비 적격성 검증은 별도 증거다.

텍스트 대안: CLI가 요청하고 InstallationStore가 범위를 직렬화한다. ProcessController는 같은 설치의 프로세스만 확인/제어한다. SafeDiagnostics는 안전한 결과만 출력하고 DataPreservationCheck는 기본 제거가 기존 자료를 보존했는지 대조한다.
