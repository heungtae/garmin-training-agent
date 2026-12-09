# 구성요소 목록

## 현재 기준 커밋 확인

### U2 소유 스키마 등록 목록

`spec/u1/u2-owned-registry.json`은 LLM 요청·응답·평가 스키마의 ID 및 파일을 가리킨다.

### 저장소 시작 안내

`README.md`는 하네스 시작 방법을 설명한다. 현재 제품 소스 인벤토리는 Git 경로 목록을 기준으로 확인했다.

### 제품 요구사항 문서

`docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`의 INS-001·INS-008은 Linux/Rust 설치 수명주기 및 CLI 경계를 정의한다.

| 이름 | 책임 | 직접 의존성 |
| --- | --- | --- |
| U1 교환 스키마 | `common`, C01~C08 형식과 고정 ID | Draft 2020-12 |
| U2 소유 스키마 | LLM 요청, 응답, 평가 형식 보존 | Draft 2020-12, 공통 스키마 |
| U1 구조 검증 | registry를 검증기로 연결 | 두 registry manifest, jsonschema, referencing |
| 합성 계약 테스트 | 필드 구조, 호환 차단, 승인 산출물 보존 검사 | U1 구조 검증, 벡터, unittest, hashlib |
| 제품 요구사항 문서 | 업무 흐름, 데이터, 외부 연동 전제 정의 | `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md` |
