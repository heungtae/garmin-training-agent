# 구성요소 목록

| 이름 | 책임 | 직접 의존성 |
| --- | --- | --- |
| U1 교환 스키마 | `common`, C01~C08 형식과 고정 ID | Draft 2020-12 |
| U2 소유 스키마 | LLM 요청, 응답, 평가 형식 보존 | Draft 2020-12, 공통 스키마 |
| U1 구조 검증 | registry를 검증기로 연결 | 두 registry manifest, jsonschema, referencing |
| 합성 계약 테스트 | 필드 구조, 호환 차단, 승인 산출물 보존 검사 | U1 구조 검증, 벡터, unittest, hashlib |
| 제품 요구사항 문서 | 업무 흐름, 데이터, 외부 연동 전제 정의 | `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md` |

## 제품 요구사항 문서

§4.1 INS-001~010은 설치, 등록, 실행과 운영의 요구사항을, §10의 AT-001은 초기 설정과 스케줄 등록 이후 정기 실행을 확인하는 기준을 제시한다. V-01~V-05는 이 문서 범위를 보완할 독립 검증 준비 항목이다.
