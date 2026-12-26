# 코드 구조

| 경로 | 분류 | 책임 |
|---|---|---|
| `spec/u1/*.schema.json` | 모델 및 교환 스키마 | 버전과 참조 고정, 구조 제약 |
| `spec/u1/*registry.json` | 검증 구성 | 공용 허용 목록과 별도 U2 소유 목록 |
| `tests/u1/u1_validation.py` | 검증 유틸리티 | 로컬 리소스 등록 및 검증기 생성 |
| `tests/u1/case_vectors.py`, `contract-cases.json` | 합성 입력 | fixture 복제 및 사례별 구조 변형 |
| `tests/u1/approved_digests.py` | 회귀 기준 | 승인본의 LF 정규화 SHA-256 지문 |
| `tests/u1/test_*.py` | U1 구조 회귀 | 메타스키마, 레지스트리, 계약 사례 |
| `tests/u1/check_preserved_contracts.py` | 별도 보존 검증 | 승인 벡터와 U2 소유 구조 보존 |
| `tests/u1/requirements.txt` | 검증 의존성 구성 | JSON Schema 검증기 버전 고정 |
| `docs/`, `README.md` | 제품 및 작업 문서 | 요구사항과 온보딩 |

기준 커밋의 제품 트리에서 Rust crate, 설치 스크립트, 로컬 DB 마이그레이션 및 런타임 어댑터는 확인되지 않았다.
