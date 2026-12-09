# 의존성

## 현재 기준 커밋 확인

후속 R-05 통합은 #12의 보호된 등록 의도, #14의 확정 설정 개정, #15의 실제 timer/oneshot 소유 근거를 요구한다. 이번 기준 조사 및 기반 배정에서 해당 의존성의 충족을 확인하지 않았다.

`test_contract_cases.py`와 `check_preserved_contracts.py`는 `case_vectors.py`와 `u1_validation.py`를 소비한다. `u1_validation.py`가 `spec/u1/`의 파일을 읽고 로컬 참조 자원을 구성한다. `C02.schema.json`은 C01을 참조하며 공통 정의는 `common.schema.json`에 있다. U2 보존 검사는 기본 registry에 U2 소유 세 스키마를 덧붙인다. 네트워크 자원 조회는 기본 registry 검증에서 거부되는 동작이 테스트로 정의되어 있다. Garmin, Drive, Calendar 및 LLM 제공자는 제품 요구사항의 외부 전제이며 이 코드 경로에서 호출되지 않는다.
