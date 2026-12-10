# 코드 구조

| 경로 | 역할 |
| --- | --- |
| `spec/u1/` | 공통 및 U2 소유 스키마, 두 registry manifest |
| `tests/u1/u1_validation.py` | 고정 registry와 구조 검증기 생성 |
| `tests/u1/case_vectors.py`, `contract-cases.json` | 합성 입력, 사례 변형과 기대 판정 |
| `tests/u1/test_*.py` | 스키마, 참조 해석, 계약 사례 검증 |
| `tests/u1/check_preserved_contracts.py`, `approved_digests.py` | 기존 벡터와 U2 소유 계약 보존 확인 |
| `docs/` | 사용자 요구사항, 설계 결정 안내 |

`src/`, 앱 패키징 설정 및 HTTP 진입점은 추적 파일에서 확인되지 않았다.

## R-05 집중 조사 경로

`README.md`의 시작 안내와 `docs/`의 요구사항 및 결정 안내를 상세 조사했다. 이전 조사에 기록된 스키마와 테스트 경로는 이 범위 밖이다.
