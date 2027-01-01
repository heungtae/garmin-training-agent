## Developer Code Scan Results

### Scan Coverage
- **Analyzed deeply**: `./`의 제품 Rust·Python 모듈과 호출 흐름, Cargo 설정, 스키마 및 등록부, 검증 스크립트와 테스트 로직. 대량 합성 fixture는 구조·전체 사례 변형을 분석했다.
- **Skimmed only**: 없음. 문서 및 이전 검증 기록은 현재 구현·현재 검증 결과와 구분했다.
- **Left out**: AI-DLC 런타임 및 `aidlc/` 작업공간, Git 무시 파일, 빌드 산출물, 의존성 및 캐시.
- 저장소 외부 서비스나 실행 환경은 소스 스캔 범위에 포함되지 않는다.

### Packages Found
- `garmin-training-agent` — Rust 2024 Cargo 패키지, Ubuntu 설치·실행 제어 및 연동 경계.
- `src/u1_exchange` — Python 교환 문서·검증 모듈.

### Build System
- Cargo workspace (`Cargo.toml`, `crates/u2-linux-agent/Cargo.toml`); Python 테스트 요구사항 파일 존재.

### APIs Discovered
- Garmin Personal API 수집 코드에 토큰 POST, 활동 목록 GET, 활동 상세 GET이 있다. 저장 또는 스케줄링은 해당 모듈의 범위 밖이다 (`activity_collection.rs:1-15`).
- 분석 게시·Drive 수신·정책·Calendar 모듈은 후속 어댑터를 위한 소유 경계 주석이다. 실제 연동 구현 또는 지원의 증거가 아니다.

### Frameworks & Libraries
- Rust 1.93.1; `reqwest` 0.12.28, `serde` 1.0.230, `serde_json` 1.0.157, `sha2` 0.10.9, `libc` 0.2.192.

### Test Coverage
- `tests/u1/`, `tests/u1_exchange/`, `tests/r05/`, `crates/u2-linux-agent/tests/`와 Rust 인라인 테스트를 발견했다. 이번 조사에서 실행하지 않았으며 통과 여부와 커버리지는 확인하지 않았다.

### Code Quality Indicators
- README는 앱 소스가 없고 제품 범위가 미정이라고 기술하지만 현재 소스와 요구사항 문서가 존재하므로 최신 상태가 아니다.
- `rust-toolchain.toml`은 rustfmt와 clippy를 지정하고 `scripts/verify-u2-l01.sh`는 해당 검사를 포함한다. 사용자 작성 GitHub CI 설정과 별도 수치 coverage 설정은 발견하지 못했다.

### Technical Debt Signals
- 수집 모듈의 빈 페이지는 완전 수집의 증명이 아니고 오류 및 한계는 별도 상태로 표시된다 (`activity_collection.rs:53-85`).
- ChatGPT·Drive 실제 지원 범위는 문서상의 요구와 구분하여 별도 검증해야 한다.

## Handoff Summary
- **Intent-relevant finding**: `projection.py:29-37,64-111`은 정책 주체, 현재 동의, 정책 digest, 허용 필드와 연결된 경로 및 원문 분류 결과를 검증한다. 검증되지 않은 정책과 동의는 거부하므로 #3 검증 범위를 정할 때 이 경계를 제거하거나 완화하는 근거로 삼으면 안 된다.
- **Risks / follow-up**: 제품의 Drive·GitHub 게시와 승인 계획 수신은 주석상의 후속 경계다 (`analysis_publication.rs`, `plan_admission.rs`). 실제 ChatGPT 도구 접근·쓰기·한도는 이 스캔으로 입증되지 않았다. 테스트·실서비스 호출은 실행하지 않았다.
- **Scope compare**: 최초 부분 초안은 `NARROWER`; 추가 소스·스키마·테스트 조사 후 전체 초안은 `COVERS`로 확인되었다. 비교 도구는 매번 임시 초안을 제거했다. 스테이징 timestamp 검사는 `VALID`, fingerprint 일치였다.
- C05의 목표와 세션은 `running` 상수지만 공통 운동 타입에는 `swimming`이 있다 (`spec/u1/C05.schema.json`, `common.schema.json`). 이는 수영 계획의 실행 지원을 의미하지 않는다.
- **Snapshot**: commit `e160271bea16214c967c95bdabc419ad46535c46`; source `git:56ac1b2928f74b3f5b31249c2ecb3e02192ac4fc`; store `sha256:113230a7fbcc28cd8782cf0188dfa751a12076822c07908cb75580e30bc074b6`.
