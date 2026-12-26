# 동시 요청

[승인 원문](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/scalability-design.md)과 [비기능 요구사항](../nfr-requirements/scalability-requirements.md)을 L01에 적용한다.

## 동시 요청

상류 요구사항은 NFR5.2이다.

설치·제거의 동시 요청은 같은 제품 상태를 직렬화한다. 기대 개정과 확인된 범위를 실제 상태에 대조해 취소·충돌·부분 실패에서 신규 등록 중복이나 범위 밖 변경을 차단한다. 목적별 실행 잠금 및 부하 한도는 해당 실행 기능에서 검증한다.
