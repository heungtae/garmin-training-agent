## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**: `spec/u1/` 및 `tests/u1/`에서 스키마, registry와 테스트 진입점을 조사했다. 제품 코드 표면은 이 두 디렉터리로 한정된다.
- **Skimmed only**: `docs/`, `README.md`, 루트 작업 지침 및 승인 U1 입력 문서에서 목적과 작업 범위를 확인했다.
- **Left out**: 생성된 작업 런타임, 이전 감사 로그, 의존성 캐시 및 무시된 빌드 산출물.

### Packages Found

- `spec/u1/` — JSON Schema 정적 계약. 공통과 U2 소유 manifest를 분리한다.
- `tests/u1/` — Python 기반 합성 구조 검증.

### Build System

- **Type**: Python `unittest` 기반 검증. 별도 제품 빌드 설정은 확인되지 않았다.
- **Config Files**: `tests/u1/requirements.txt`.
- **Build Dependencies**: Python 테스트 → jsonschema 및 referencing → 로컬 계약 파일.

### APIs Discovered

- `tests/u1/u1_validation.py`의 고정 registry, U2 보존 registry, 구조 검증기.
- `spec/u1/registry.json`의 공통 자원 9개 및 C03 Detail fragment, 별도 `u2-owned-registry.json`의 U2 자원 3개.

### Frameworks & Libraries

- `jsonschema[format]==4.19.2`가 Draft 2020-12 메타스키마와 문서 구조를 검사한다. `referencing.Registry`가 로컬 자원을 해석한다.

### Test Coverage

- `test_registry.py`, `test_schemas.py`, `test_contract_cases.py`와 별도 `check_preserved_contracts.py`.
- 소스 기준 공통 사례 43건과 U2 소유 사례 11건. 이번 조사에서 실행 또는 정량 커버리지 측정은 하지 않았다.

### Code Quality Indicators

- 테스트 구조 및 승인 체크섬 비교가 존재한다. 추적 파일 목록에서 별도 CI나 린트 설정은 확인되지 않았다.
- README의 초기 상태 설명은 현재 계약·테스트 파일을 반영하지 않는다.

### Technical Debt Signals

- `u1_validation.py`의 기존 `json.loads`는 계약 리소스를 읽는다. 현재 검증 진입점은 이미 객체화된 합성 문서의 구조를 판정한다.
- `approved_digests.py`의 SHA-256은 승인한 파일 바이트 확인용이다. U1의 JCS 문서 해시 및 GTA-NUMERIC-1 계산과 그 합성 판정은 후속 구현 범위다.

## Handoff Summary

- **Intent-relevant finding**: 구조 검증의 호환 기준은 `spec/u1/registry.json`과 `tests/u1/test_registry.py`, `tests/u1/test_contract_cases.py`에 있다. 병합 기준은 #8 커밋 `1d0205c8`이다.
- **Risks / follow-up**: 공통 registry의 폐쇄성, C03 Detail 허용 경계, C01~C08 및 U2 소유 계약과 원본 벡터 보존을 확인한다. 승인 U1 기능 설계에 따라 문서 전체 정규화 해시와 수치 의미 검증을 설계하고 합성 입력으로 대조한다. 실제 외부 서비스 연동과 소비자 도구 적격성은 별도 미검증 상태다.
