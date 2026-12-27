## Developer Code Scan Results

### Scan Coverage
- **Analyzed deeply**: 저장소 루트의 프로젝트 작성 소스와 설정 `./`: `crates/u2-linux-agent/src/`, `src/u1_exchange/`, `spec/u1/`, `tests/`, `crates/u2-linux-agent/tests/`, `scripts/`, `docs/`, `verification/`, Cargo manifest·lock 및 사용자 작성 루트 문서. 테스트 코드와 fixture의 역할·경계 및 스키마 등록·제약을 대조했다.
- **Skimmed only**: 없음. 전체 fixture의 모든 개별 값에 대한 인수 판정이나 외부 API 전체 명세 검증을 뜻하지 않는다.
- **Left out**: `.gitignore`에 따라 빌드 산출물과 캐시, `target/`, 자격증명·개인 데이터, AI-DLC 자체 설치와 workspace. 본 코드를 실행하거나 테스트하지 않았다.

### Packages Found
- `garmin-training-agent` — Rust 2024 Cargo workspace 구성원. Ubuntu CLI, 부분 운영 제어, 로컬 C01 소비 및 미커밋 Garmin 조회 경계.
- `src/u1_exchange` — Python 교환 문서의 구조·의미·정책·계획 검증.
- `spec/u1` — JSON Schema 2020-12 공통·C01~C08 및 U2 보존 스키마와 등록부.

### Build System
- **Type**: Cargo workspace, Python unittest.
- **Config Files**: `Cargo.toml`, `crates/u2-linux-agent/Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `tests/u1/requirements.txt`, `tests/u1_exchange/requirements.txt`.
- **Build Dependencies**: Rust library와 CLI는 serde, serde_json, sha2, libc, reqwest에 의존한다. Python 교환 검증은 jsonschema/referencing과 rfc8785를 사용한다.

### APIs Discovered
- 외부 HTTPS: 미커밋 `activity_collection.rs`의 Personal API 토큰 발급, 활동 목록, 활동별 상세. 재시도·영속 cursor·스포츠 필터·CLI 연결은 구현되어 있지 않다.
- 내부 `activity_collection::collect`, C01 `verify_c01_registry`, Python `validate_document`, `validate_analysis`, `validate_projection`, 계획·처분·영수증 검증 함수.

### Frameworks & Libraries
- Rust 1.93.1; reqwest 0.12.28 blocking/rustls; serde 1.0.230; serde_json 1.0.157; libc 0.2.192; sha2 0.10.9.
- Python unittest; jsonschema[format] 4.19.2; rfc8785 0.1.4.

### Test Coverage
- **Test Directories**: `crates/u2-linux-agent/tests/`, `tests/u1/`, `tests/u1_exchange/`, `tests/r05/`; 수집 모듈에도 합성 단위 시험.
- **Test Frameworks**: Cargo test 및 Python unittest. Garmin 실조회는 opt-in ignored test.
- **Coverage Config**: 별도 수치형 coverage 설정은 확인되지 않음. 이번 코드 조사에서는 실행하지 않음.

### Code Quality Indicators
- **Linting**: rustfmt, Clippy; `scripts/verify-u2-l01.sh`가 형식·lint·release 및 테스트 명령을 명시한다.
- **CI/CD**: 사용자 작성 `.github` CI 정의는 확인되지 않음.
- **Documentation**: `README.md`는 앱 소스가 없다고 기술하지만 현재 checkout과 다르다. 원문 요구사항은 `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`.

### Technical Debt Signals
- `activity_collection.rs`는 미커밋 작업이며 개인 활동 원문을 메모리로 반환한다. 수집 결과의 빈 페이지는 `EndUnverified`, 외부 ID 정확한 `.`·`..`는 오류다.
- Drive/GitHub 게시, 승인·평가, Calendar 및 자격자료 정책 모듈은 소유 경계 주석만 존재한다.
- `registration_inputs::evaluate_registration_inputs`는 운영 경계가 unavailable이면 Hold를 반환한다. 로컬 C01 소비는 별도의 실제 배포 manifest가 필요하다.
- `verification/u2-l01-evidence.json`은 synthetic 검증과 실제 Ubuntu 미적격을 구분한다. 과거 결과를 이 조사에서 재실행하지 않았다.

## Handoff Summary
- **Intent-relevant finding**: Personal API Rust 조회는 `crates/u2-linux-agent/src/activity_collection.rs`에서 구현돼 있으나 미커밋이며, CLI·Drive·GitHub·영속 저장과 연결되지 않았다. U1 `common.schema.json`에는 러닝·수영 외 종목도 표현 가능하므로 스키마 표현 능력과 제품 우선 범위를 구분해야 한다.
- **Risks / follow-up**: 개인 API의 응답·완전성은 변경 가능하다. 소스 코드 상태와 외부 서비스 실제 적격성을 혼동하지 않는다. 비밀·실제 개인 데이터를 근거에 남기지 않는다.
