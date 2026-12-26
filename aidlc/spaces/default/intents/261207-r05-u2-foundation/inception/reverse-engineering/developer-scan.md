## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**
  - `README.md`
  - `spec/u1/u2-owned-registry.json`
  - `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`
- **Skimmed only**
  - 기준 커밋의 루트 및 `docs/`, `spec/`, `src/`, `tests/` 경로 목록
- **Left out**
  - 관리되는 AI-DLC 하네스와 워크플로 기록, 생성물과 캐시

### Packages Found

- 기준 커밋에 추적된 Cargo 매니페스트, Rust toolchain 지정 및 `crates/`가 없다. `src/u1_exchange/`와 `tests/`의 Python 파일은 경로만 확인했다.
- #11 참조의 Cargo 멤버는 `crates/u2-linux-agent` 하나이며 패키지는 `garmin-training-agent`다.

### Build System

- 기준 커밋에서 U2 빌드 구성은 확인되지 않았다. #11 참조는 루트 `Cargo.toml`에 resolver 3, `rust-toolchain.toml`에 Rust 1.93.1을 지정한다. 멤버 매니페스트는 edition 2024 및 rust-version 1.93.1을 지정하며 외부 의존성 섹션이 없다.

### APIs Discovered

- 현재 `spec/u1/u2-owned-registry.json`은 `LLM_REQUEST`, `LLM_RESPONSE`, `EVALUATION` 세 규격의 ID와 파일을 등록한다. 설치·제거에는 해당 목록을 수정할 근거가 없다.
- #11에서 `operation_control/installation.rs`의 `installation_identity`는 설치 실행 파일의 장치 번호, inode, ctime, ctime_nsec를 조합한다. 같은 설치 경로의 다른 파일을 구분하며, 별도 영속 도메인 ID라는 증거는 없다.
- #11의 `operation_control.rs`의 `MaintenanceRequest`에는 예약 상태 두 개가 있다. `main.rs`의 `--confirm`은 별도로 설치 파일 식별 문자열을 대조한다. `installation.rs`의 보호된 제거 기록 역시 설치 식별 문자열만 보존한다. 세 표현을 승인 설계의 완전한 요청 및 확인 범위로 해석할 수 없다.

### Frameworks & Libraries

- SRS DEC-001은 설치 프로그램에 Rust를 요구한다. #11 참조는 표준 라이브러리만 선언된 매니페스트를 제공한다.

### Test Coverage

- 현재 `tests/u1/`와 `tests/u1_exchange/`는 경로만 확인했다. #11에는 `crates/u2-linux-agent/tests/cli.rs`와 인라인 테스트가 있다. 실행 결과·커버리지·Ubuntu 관리자 검증은 이번 스캔 범위 밖이다.

### Code Quality Indicators

- #11의 Rust 도구체인에는 Clippy 및 rustfmt가 포함된다. 현재 README는 초기 환경 설명을 유지하며 추적된 U1 구현 파일을 반영하지 않는다.

### Technical Debt Signals

- 현재 저장소의 설치 기능 요구사항과 Cargo 구현 부재 사이에 격차가 있다. #11 참조의 설치·확인 모델은 복사 범위를 선별해야 하며 systemd 동작, 호스트 변경, 실행 파일 삭제는 배정 범위 바깥이다.

## Handoff Summary

- **Intent-relevant finding**: `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md:88`의 INS-001과 `:95`의 INS-008이 Linux Rust 및 CLI 경계를 규정한다. Cargo workspace와 설치 식별·확인 표현의 구현 후보는 보존된 #11 참조에 있다.
- **Risks / follow-up**: 승인된 R-05 설계의 `functional-spec.md:5–13`은 `UNINSTALL`, 동일 범위 `affectedObjectRefs`·`confirmedImpact`와 #12 등록 의도, #14 설정 개정, #15 시스템 관측의 소유 근거를 별도로 요구한다. 이번 추출에서 확인된 제거 요청의 데이터 경계만 재사용 후보로 다루고 실제 제거·근거 발행·Ubuntu 관리자 검증은 후속 통합으로 남긴다.
