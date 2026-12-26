# 의존성

`tests/u1/requirements.txt`가 `jsonschema[format]==4.19.2`를 직접 고정한다. `referencing`은 검증 하네스에서 가져오며 별도 핀은 이 파일에 없다.

- `test_contract_cases.py` → `case_vectors.py`, `u1_validation.py`.
- `test_schemas.py` → `approved_digests.py`, `u1_validation.py`.
- `test_registry.py` → `test_schemas.py`, `u1_validation.py`, `referencing`.
- `check_preserved_contracts.py` → 위 스키마·참조 헬퍼와 지문·벡터 도우미.
- `u1_validation.py` → 두 manifest와 스키마 파일. 공통 registry는 U2 소유 manifest를 소비하지 않으며 보존용 확장이 공통 registry에 의존한다.

U2 및 U3는 U1 명세를 각각 소비하도록 설계되어 있다. 실제 Garmin·GitHub·Drive·Calendar·외부 LLM 서비스 적격성과 Rust 도구·크레이트 조합 호환성은 이 의존 그래프로 확인할 수 없다.
