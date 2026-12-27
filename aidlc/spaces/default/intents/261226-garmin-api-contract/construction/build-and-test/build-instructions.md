# 빌드 지침

- Rust 1.93.1과 Cargo, `Cargo.lock`에 고정된 의존성 및 캐시가 필요하다. 의존성이 캐시에 없으면 신뢰할 수 있는 네트워크에서 `cargo fetch --locked`를 실행한다.
- 작업 디렉터리에서 `cargo build --locked --offline -p garmin-training-agent`를 실행한다. 빌드에는 Garmin 키가 필요하지 않다.
- 수집 범위 시험은 `../code-generation/unit-test-instructions.md`의 명령을 사용한다. 실연동 시험은 키가 설정되고 명시적으로 실행할 때만 실시한다.
- 캐시 누락은 의존성 준비 문제로, 컴파일 오류는 소스·도구 버전 문제로 기록한다. 키·토큰·개인 원문을 오류에 출력하지 않는다.
