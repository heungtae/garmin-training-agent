## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**
  - `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`
  - `spec/u1/registry.json`
  - `spec/u1/u2-owned-registry.json`
  - `src/u1_exchange/`
  - `tests/u1/test_contract_cases.py`
  - `tests/u1/u1_validation.py`
  - `tests/u1/requirements.txt`
  - `tests/u1_exchange/requirements.txt`
  - `tests/u1_exchange/test_exchange_integration.py`
- **Skimmed only**
  - `./`
  - `docs/`
  - `spec/u1/`
  - `tests/u1/`
  - `tests/u1_exchange/`
  - `./`는 기존 issue-9 전체 상세 범위를 이 조사에서 다시 입증하지 못해 개략 범위로 낮춘 기록이다. 상위 개략 경로의 하위에 있는 위 상세 경로는 이번 조사로 재검증했다.
- **Left out**
  - AI-DLC 런타임과 업무 기록은 제품 트리의 스캔에서 제외했다. 지정된 참고 커밋에서 경로·책임 근거만 조회했다.
  - 빌드 산출물, 의존성 디렉터리 및 도구 캐시와 로컬 자격 증명 및 실제 활동 데이터는 열지 않았다.

### Packages Found

- `src/u1_exchange/` — Python 로컬 검증 모듈. 구조 및 JCS 해시, 활동 지표와 기간, 투영·동의, 계획 개정·처분 및 결과 영수증을 검증한다.
- `spec/u1/` — Common/C01–C08 및 U2 소유 LLM_REQUEST, LLM_RESPONSE, EVALUATION의 스키마 자원. 구성요소별 등록부를 사용한다.
- `crates/u2-linux-agent/` — 참고 커밋 `fe461ab`의 Rust 설치 인스턴스 및 제거 요청 확인 기반. 현재 HEAD의 제품 경로에는 없다.

### Build System

- **Type** — 기존 U1 확인 경로는 Python 모듈 및 `unittest` 기반이다. Rust Cargo 워크스페이스는 참조 기반에 있다.
- **Config Files** — `tests/u1/requirements.txt`, `tests/u1_exchange/requirements.txt`. `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`은 `fe461ab`의 참조 파일이다.
- **Build Dependencies** — 교환 검증 테스트의 requirements가 구조 검증 requirements를 재사용한다. Rust 기반과 U1 Python 구현 사이의 런타임 결합은 확인되지 않았다.

### APIs Discovered

- `documents.validate_document`는 바이트와 고정 스키마 ID로부터 `Document`를 생성한다. 구조 검사와 전체 문서 JCS 해시를 제공한다.
- `analysis.validate_analysis`, `projection.validate_projection`, `plans.validate_plan`, `plans.check_revision`, `plans.validate_disposition_impact`, `plans.validate_receipt`가 소비자 제공 근거와 의미를 검증한다. 이는 R-05 설치·스케줄 관측 경로와 별개의 U1 모듈 호출 경계다.

### Frameworks & Libraries

- JSON Schema Draft 2020-12, `jsonschema[format]==4.19.2`, `rfc8785==0.1.4`, `referencing`, Python 표준 라이브러리. `referencing`의 독립 버전은 확인한 requirements에 명시되지 않았다.

### Test Coverage

- **Test Directories** — `tests/u1/`, `tests/u1_exchange/`. 구조 검사와 합성 통합 테스트를 확인했다. 통합 테스트에는 C01/C02, 분석·투영 조합, 구조 검사 성공 후 의미 검사 실패 및 동시 반복 검사가 있다.
- **Test Frameworks** — Python `unittest`.
- **Coverage Config** — 상세 범위에서 전용 커버리지 설정의 근거를 확인하지 못했다. 테스트 실행 및 실환경 검증은 이번 조사에서 미실시다.
- 참조 커밋 `21ef58b`의 `tests/r05/`는 등록 입력 합성 사례다. `c36ba56`에서 준비한 독립 검증 V-01~V-05는 후속 인수 기준이다.

### Code Quality Indicators

- **Linting / CI/CD** — 이번 상세 범위에 검증된 구성 또는 CI 실행 결과가 없다.
- **Documentation** — 요구사항 문서 §4.1 INS-001~008과 §7 AT-001이 설치·운영 및 관측 경계의 상위 근거다.

### Technical Debt Signals

- 목표 브랜치에는 Cargo 작업공간과 설치 식별 모듈, 등록 입력용 합성 테스트가 아직 없다. 참조 커밋의 범위를 전체 브랜치 병합 없이 선별할 필요가 있다.
- 공개 Common/C01~C08과 U2 소유 스키마의 경계를 보존해야 한다. 등록 입력 명세는 설치 식별, 보호된 의도, 확정 설정 개정의 실제 읽기 경계가 통합 단계에서 확인되어야 한다고 명시한다.

## Handoff Summary

- **Intent-relevant finding** — `f1be543`의 현재 제품 경로에서 확인된 실행 로직은 U1 교환 검증이다. `fe461ab`은 Rust의 `installation_identity`와 `confirmed_removal_request`, `21ef58b`는 등록 입력 명세·합성 사례를 소유한다. `registration-inputs.md`의 참조 기준은 설치 인스턴스와 `configurationId`, `configurationRevision`, `scheduleId`, 기존 `jobPurpose`를 대조하고, 재시도에서 근거를 다시 관측하는 것이다.
- **Risks / follow-up** — 보호된 저장·확정 개정의 실물 가용성, 입력 불일치 시 차단, 새 관측 및 공유 형식 호환성은 코드 생성·검증에서 확인해야 한다. 실제 timer/oneshot 대조·발행과 #11 재개는 후속 작업이다.
