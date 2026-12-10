# 구성요소 목록

| 이름 | 책임 | 직접 의존성 |
| --- | --- | --- |
| U1 교환 스키마 | `common`, C01~C08 형식과 고정 ID | Draft 2020-12 |
| U2 소유 스키마 | LLM 요청, 응답, 평가 형식 보존 | Draft 2020-12, 공통 스키마 |
| U1 구조 검증 | registry를 검증기로 연결 | 두 registry manifest, jsonschema, referencing |
| 합성 계약 테스트 | 필드 구조, 호환 차단, 승인 산출물 보존 검사 | U1 구조 검증, 벡터, unittest, hashlib |
| 제품 요구사항 문서 | 업무 흐름, 데이터, 외부 연동 전제 정의 | `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md` |

## R-05 등록 입력 초점 분석

### R-05 입력 구성요소 (승인 설계)

| 구성요소 | 책임 | 소비자 |
| --- | --- | --- |
| #12 보호된 등록 의도 | 등록 시도를 대조할 보호된 영속 의도 제공 | #15 OperationControl |
| #14 확정 설정 개정 | 유효 설정의 구성 ID 및 확정 개정 제공 | #15 OperationControl |
