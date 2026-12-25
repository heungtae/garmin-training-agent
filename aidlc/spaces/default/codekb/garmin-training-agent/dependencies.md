# 의존성

- C02는 C01을 참조한다. C01 및 C03–C08, EVALUATION은 common을 참조한다. LLM 요청·응답 스키마에 다른 계약 URN 참조가 없다.
- `test_contract_cases`는 `case_vectors`와 `u1_validation`을, `test_schemas`는 `approved_digests`와 `u1_validation`을, `test_registry`는 `test_schemas`와 `u1_validation`을 사용한다. 보존 검사는 이 모듈들을 함께 사용한다. 이 검증 모듈의 내부 순환 가져오기는 확인되지 않았다.
- 검증 도구는 Python, `jsonschema`, `referencing`을 사용한다. 로컬 레지스트리는 목록 밖의 리소스 참조를 거부한다.
- R-05의 설계 입력은 #12 영속 의도와 #14 확정 설정 개정이며, #15가 발행하고 #11이 제거 시 소비한다. 이는 배정에서 정한 책임과 입력이다. 현재 소스에는 이 연결을 입증할 제품 등록 경로가 없다.
