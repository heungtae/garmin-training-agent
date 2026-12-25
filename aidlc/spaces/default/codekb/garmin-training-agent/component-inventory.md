# 구성요소 목록

| 이름 | 책임 | 직접 의존성 |
| --- | --- | --- |
| U1 교환 스키마 | `common`, C01~C08 형식과 고정 ID | Draft 2020-12 |
| U2 소유 스키마 | LLM 요청, 응답, 평가 형식 보존 | Draft 2020-12, 공통 스키마 |
| U1 구조 검증 | registry를 검증기로 연결 | 두 registry manifest, jsonschema, referencing |
| 합성 계약 테스트 | 필드 구조, 호환 차단, 승인 산출물 보존 검사 | U1 구조 검증, 벡터, unittest, hashlib |
| 제품 요구사항 문서 | 업무 흐름, 데이터, 외부 연동 전제 정의 | `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md` |

## 공통 및 U2 소유 스키마 등록부

`spec/u1/registry.json`은 Common/C01~C08 및 C03 Detail을, `u2-owned-registry.json`은 LLM 요청, 응답, 평가를 열거한다. 이번 상세 확인은 두 등록부를 대상으로 했다. 개별 스키마 설명은 이전 조사 기록을 유지한다.

## U1 구조 검증

`tests/u1/u1_validation.py`는 두 등록부의 고정 식별자와 경로를 대조하고 구조 테스트용 검증기를 만든다.

## 합성 계약 테스트

`tests/u1/test_contract_cases.py`의 구조 검증과 `tests/u1_exchange/test_exchange_integration.py`의 교환 검증 조합을 확인했다.

## U1 교환 문서 검증

`src/u1_exchange/`는 로컬 U1 계약과 문서, 분석, 정책, 시간 및 계획을 검증한다.

## 제품 요구사항 문서

`docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`의 설치·운영 및 검증 요구사항을 대조했다.
