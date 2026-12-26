# 권한·경로와 계약 검사

[승인 원문](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/security-design.md)과 [비기능 요구사항](../nfr-requirements/security-requirements.md)을 L01에 적용한다.

## 권한·경로와 계약 검사

상류 요구사항은 NFR1.1, NFR1.2, NFR5.1이다.

설치 관리 권한과 런타임의 비-root 실행을 분리한다. 승인된 OS 권한 경계를 확인하고, 고정 허용 루트·소유자·심볼릭 링크를 검사한 뒤 변경한다. 진단은 허용 필드만 출력하고 비밀값·보호 참조·원문 데이터 및 전체 환경을 제외한다. C01 구조 검사와 U1 전체 JSON JCS·SHA-256 검증을 구분한다.
