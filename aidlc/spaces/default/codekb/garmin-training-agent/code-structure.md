# 코드 구조

| 영역 | 분류 | 파일과 역할 |
|---|---|---|
| `spec/u1/` | 데이터 계약·설정 | `*.schema.json`은 구조 및 제약을 선언한다. `registry.json`과 `u2-owned-registry.json`은 ID를 파일에 연결한다. |
| `tests/u1/` | 테스트·도우미 | `test_schemas.py`, `test_registry.py`, `test_contract_cases.py`, `check_preserved_contracts.py`가 검증을 구성한다. `u1_validation.py`가 레지스트리 및 검사기, `case_vectors.py`가 합성 사례, `approved_digests.py`가 해시 비교를 제공한다. |
| `tests/u1/` | 테스트 설정·데이터 | `requirements.txt`는 검증 의존성을 선언한다. `contract-cases.json`은 기준 문서와 사례를 보관한다. |
| `docs/` | 문서 | `GARMIN_TRAINING_AGENT_REQUIREMENTS.md`에 제품 요구사항이 있고 `decisions/README.md`에 ADR 작성 규칙이 있다. |

모델·라우팅·서비스·저장소·마이그레이션에 해당하는 제품 실행 코드가 없다.
