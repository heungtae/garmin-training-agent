# 의존성

`test_contract_cases.py`와 `check_preserved_contracts.py`는 `case_vectors.py`와 `u1_validation.py`를 소비한다. `u1_validation.py`가 `spec/u1/`의 파일을 읽고 로컬 참조 자원을 구성한다. `C02.schema.json`은 C01을 참조하며 공통 정의는 `common.schema.json`에 있다. U2 보존 검사는 기본 registry에 U2 소유 세 스키마를 덧붙인다. 네트워크 자원 조회는 기본 registry 검증에서 거부되는 동작이 테스트로 정의되어 있다. Garmin, Drive, Calendar 및 LLM 제공자는 제품 요구사항의 외부 전제이며 이 코드 경로에서 호출되지 않는다.

## R-05 후속 검증 의존성

V-01은 설치 인스턴스, #12 보호된 등록 의도, #14 확정 설정 개정과 실제 timer/oneshot의 일치를 대조한다. 발행 결과를 독립 확인한 뒤 V-02~V-05를 실행하며, 승인된 격리 Ubuntu 환경과 관리자 자격 및 systemd 저하 영향 확인이 필요하다.
