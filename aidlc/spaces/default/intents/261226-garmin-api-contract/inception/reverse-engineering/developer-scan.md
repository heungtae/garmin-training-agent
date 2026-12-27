## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**: 저장소 전체 `./`. Rust 워크스페이스·운영/계약/등록 입력 코드, Python U1 검증 코드, 전체 스키마 구조·제약 및 등록 목록, 테스트 동작과 합성 fixture 구조·사례를 조사했다.
- **Analyzed deeply**: 요구사항 문서, 빌드·검증 스크립트 및 기록된 환경별 검증 증거를 대조했다. 스키마는 기계적으로 모든 제약·참조를 추출해 확인하고 사례 데이터는 각 사례의 변경 경로와 기대 결과를 확인했다.
- **Skimmed only**: 없음. 조사 범위는 코드 및 계약 이해를 위한 분석이며 모든 데이터 값의 개별 수동 감사나 실행 검증은 아니다.
- **Left out**: 빌드 산출물, 캐시, 의존성, 비밀·개인 데이터, AI-DLC 런타임 및 작업 기록.

### Packages Found

- Rust `garmin-training-agent`: Linux CLI와 로컬 실행 제어.
- Python `u1_exchange`: 교환 문서와 의미 검증.

### Build System

- **Type**: Cargo workspace.
- **Config Files**: `Cargo.toml`, `crates/u2-linux-agent/Cargo.toml`, `rust-toolchain.toml`.
- **Build Dependencies**: 워크스페이스가 U2 패키지를 포함하며 패키지는 libc, serde, serde_json, sha2를 명시한다.

### APIs Discovered

- 제품 CLI: `install`, `init`, `run`, `stop`, `remove`; Garmin HTTP 요청 구현은 activity_collection 경계에 없다.
- C01 로컬 레지스트리 검증: `contract_consumer::verify_c01_registry`는 C03~C08과 fixture 바이트를 확인한다.
- U1 Python: 엄격 JSON·JCS, 정밀 수치·기간, C03 분석·C04 정책 투영·C05~C08 계획/처분/결과 검증.

### Frameworks & Libraries

- Rust 1.93.1; libc 0.2.192, serde 1.0.230, serde_json 1.0.157, sha2 0.10.9.
- Python U1 문서 검증은 jsonschema 4.19.2 및 rfc8785 0.1.4와 referencing 사용.

### Test Coverage

- **Test Directories**: `crates/u2-linux-agent/tests/`, `tests/u1/`, `tests/u1_exchange/`, `tests/r05/`.
- **Test Frameworks**: Rust cargo test, Python 테스트.
- **Coverage Config**: 이번 조사에서 확인하지 않음.

### Code Quality Indicators

- **Linting**: Rust 도구 체인에 rustfmt와 clippy 명시.
- **CI/CD**: 제품 검증 스크립트 `scripts/verify-u2-l01.sh`; 별도 CI 정의는 확인되지 않았다.
- **Documentation**: README는 초기 구조만 기술하므로 현재 소스와 맞지 않는다.

### Technical Debt Signals

- Garmin 수집 모듈은 주석만 있으며 HTTP·커서 어댑터가 없다. 등록 입력의 운영 경계는 `Unavailable`로 항상 Hold다.
- 다른 U2 도메인 경계 여러 개도 후속 구현을 나타내는 주석이다. 제품 제공용 C01 release manifest와 실제 지원 Ubuntu 적격성은 기록된 근거에서 미확인이다.

## Handoff Summary

- **Intent-relevant finding**: `crates/u2-linux-agent/src/activity_collection.rs:1`은 수집 소유 경계만 선언하고, `src/main.rs`의 실행 경로는 C01 검증 및 프로세스 시작에 연결되어 있다.
- **Risks / follow-up**: 신규 수집은 저장·인증·실행 경계와 연계가 필요하다. 등록·정책과 여러 서비스의 운영 어댑터는 미구현이므로 기능을 가정하지 않는다. 이번 코드 조사에서는 테스트와 실연동을 실행하지 않았다.
