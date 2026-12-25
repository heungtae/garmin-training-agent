# 의존성

`test_contract_cases.py`와 `check_preserved_contracts.py`는 `case_vectors.py`와 `u1_validation.py`를 소비한다. `u1_validation.py`가 `spec/u1/`의 파일을 읽고 로컬 참조 자원을 구성한다. `C02.schema.json`은 C01을 참조하며 공통 정의는 `common.schema.json`에 있다. U2 보존 검사는 기본 registry에 U2 소유 세 스키마를 덧붙인다. 네트워크 자원 조회는 기본 registry 검증에서 거부되는 동작이 테스트로 정의되어 있다. Garmin, Drive, Calendar 및 LLM 제공자는 제품 요구사항의 외부 전제이며 이 코드 경로에서 호출되지 않는다.

## 교환 모듈과 R-05 참조

`documents.py`는 Common 및 C01~C08 고정 등록부, `jsonschema`, `referencing`, `rfc8785`를 사용한다. `numeric_period.py`는 문서 오류 형식을 공유하며 표준 라이브러리의 `Fraction` 및 `ZoneInfo`를 사용한다. `analysis.py`와 `plans.py`는 문서·수치 모듈을 사용하고 `projection.py`는 문서 모듈과 C03 식별자를 사용한다.

R-05 후속 입력 대조의 참조 근거는 `fe461ab` 설치 식별 기반, `21ef58b` 보호된 등록 의도·확정 개정 계약, `c36ba56` 독립 검증 준비다. 실제 서비스 접근, 저장 보호 및 설정 공급자의 보장은 별도 검증을 요구한다.
