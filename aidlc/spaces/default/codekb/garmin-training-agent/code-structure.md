# 코드 구조

| 경로 | 역할 |
| --- | --- |
| `spec/u1/` | 공통 및 U2 소유 스키마, 두 registry manifest |
| `tests/u1/u1_validation.py` | 고정 registry와 구조 검증기 생성 |
| `tests/u1/case_vectors.py`, `contract-cases.json` | 합성 입력, 사례 변형과 기대 판정 |
| `tests/u1/test_*.py` | 스키마, 참조 해석, 계약 사례 검증 |
| `tests/u1/check_preserved_contracts.py`, `approved_digests.py` | 기존 벡터와 U2 소유 계약 보존 확인 |
| `docs/` | 사용자 요구사항, 설계 결정 안내 |

`src/u1_exchange/`에는 교환 문서 해석과 digest(`documents.py`), 활동 완결성(`analysis.py`), 수치·기간(`numeric_period.py`), 동의·투영(`projection.py`), 계획·개정·처분 및 영수증(`plans.py`) 로직이 있다. `tests/u1_exchange/`는 이를 호출한다. HTTP 진입점의 구현 근거는 이번 초점 범위에서 확인되지 않았다.

## 기준선과 참조 변경의 경계

기준 `f1be543`에는 `Cargo.toml`, `Cargo.lock`, `crates/u2-linux-agent/`와 `tests/r05/`가 없다. `fe461ab`은 Cargo 및 설치 식별·제거 요청 기반을, `21ef58b`는 `tests/r05/`와 해당 인텐트의 등록 입력 명세를 포함한다. 이 경로들은 현재 상세 범위에서 검증한 제품 파일 범위에 포함하지 않았다.
