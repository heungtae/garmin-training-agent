# U2 기반 빌드 지침

워크트리 루트에서 저장소가 지정한 Rust 1.93.1과 rustfmt, Clippy를 사용합니다. Cargo 외부 의존성 및 로컬 서비스는 필요하지 않습니다. 도구가 없으면 `rustup toolchain list`로 설치 상태를 확인합니다.

```sh
cargo metadata --locked --offline --no-deps --format-version 1
cargo build --locked --offline --workspace
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-targets -- -D warnings
```

메타데이터에서 멤버 하나, 라이브러리 대상 하나, 직접 의존성 0개를 확인합니다. 테스트는 [단위 테스트 지침](../code-generation/unit-test-instructions.md)을 따릅니다. 기존 U1 회귀 및 계약 보존 검사에는 고정 의존성이 설치된 Python을 사용합니다. 이번 검증은 보존된 #9 가상 환경의 인터프리터를 읽기 전용으로 사용하며 대상 소스는 현재 워크트리입니다.
