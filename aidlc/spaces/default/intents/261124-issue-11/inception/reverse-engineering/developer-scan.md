# Garmin Training Agent 코드 스캔

## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**: `./`의 제품 소스 범위. `spec/u1/`의 12개 스키마와 두 로컬 레지스트리, `tests/u1/`의 검증 도우미·테스트·합성 벡터와 의존성 선언을 구조적으로 확인했다. 루트의 README 및 프로젝트 관리 규칙과 제품 요구사항에서 현재 상태 및 #11 관련 범위를 대조했다.
- **Skimmed only**: 다른 기능의 제품 요구사항, ADR 디렉터리의 용도, U2 상세 설계 중 F01과 직접 관계없는 부분. U2 승인 설계는 맥락으로 사용했다.
- **Left out**: 생성된 `.codex/`, `.agents/`, `aidlc/` 런타임과 다른 인텐트의 산출물 전반, 빌드 출력·의존성·캐시·자격증명 경로. 승인 기준과 활성 단계 지침에 필요한 문서만 별도로 참조했다.

### Packages Found

- `spec/u1/` — 버전 고정 교환 명세 — JSON Schema Draft 2020-12.
- `tests/u1/` — 로컬 구조 검증과 승인본 보존 검사 — Python. 런타임 패키지 형태의 제품 코드나 서비스 진입점은 식별되지 않았다.

### Build System

- **Type**: U1 검증은 pip로 의존성을 설치하는 Python unittest 도구다. 이 커밋에는 Cargo manifest, lockfile, Rust 소스 및 제품 설치물이 없다.
- **Config Files**: `tests/u1/requirements.txt`, `spec/u1/registry.json`, `spec/u1/u2-owned-registry.json`.
- **Build Dependencies**: 검증 도구 → 합성 fixture 및 로컬 스키마. U2/U3 제품 빌드에 해당 단위 상대편의 구현 또는 DB가 필수라는 근거는 없다.

### APIs Discovered

- 공용 계약 `common`, C01–C08, 등록된 C03 Detail 조각과 별도 U2 소유 LLM_REQUEST, LLM_RESPONSE, EVALUATION 구조가 있다.
- 검증 루트는 `fixed_registry()`, `preserved_u2_registry()`, `validator_for()`다. 제품 HTTP 서버·Garmin 호출·OS 서비스 관리 진입점은 확인되지 않았다.

### Frameworks & Libraries

- `jsonschema[format]==4.19.2`와 `referencing` 로컬 리소스 해석기를 U1 검증에 사용한다. `unittest`는 표준 라이브러리다.

### Test Coverage

- **Test Directories**: `tests/u1/`의 일반 발견 대상 및 별도 `check_preserved_contracts.py`.
- **Test Frameworks**: `unittest`, Draft 2020-12 구조 및 format 검사. 54개 벡터는 일반 43개와 U2 보존 11개로 나뉜다.
- **Coverage Config**: 제품 커버리지 설정은 확인되지 않았다. 이 스캔에서 테스트나 제품 실행은 수행하지 않았다.

### Code Quality Indicators

- **Linting**: 제품 전용 설정 미확인.
- **CI/CD**: 이 커밋의 제품 CI 워크플로 미확인.
- **Documentation**: README의 초기 부트스트랩 안내와 병합된 U1 계약 상태 사이에 차이가 있다. 제품 요구사항 및 승인 설계로 현황을 보완해 해석한다.

### Technical Debt Signals

- Python 하네스의 `test_registry.py` 및 보존 검사에서 테스트 파일의 스키마 헬퍼를 가져온다. 현 범위에서는 명세 보존 검증을 함께 실행하는 절차가 중요하다.
- 외부 권한과 런타임 의미 제약은 구조 및 지문 확인만으로 입증되지 않는다.

## Handoff Summary

- **Intent-relevant finding**: `spec/u1/registry.json`과 `tests/u1/u1_validation.py`가 생산 코드를 추가할 때 보존할 계약 경계다. #11에서 다루는 Rust 워크스페이스·CLI·Ubuntu 설치/제거는 승인된 U2 F01 설계 범위이며 기존 실행 기능은 없다.
- **Risks / follow-up**: U1 지문, 버전, 등록 경계를 보존한다. Ubuntu 지원 및 권한 실패, 제거와 삭제의 분리, 기존 데이터/예약 보존, 고정 후보의 실제 호환성은 #11 검증에서 별도로 확인해야 한다.
