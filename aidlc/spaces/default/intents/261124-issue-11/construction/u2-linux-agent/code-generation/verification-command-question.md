# U2 검증 명령 확인

이 명령은 포매터, 린트, 빌드, 합성 Rust 시험 및 U1 회귀 검사를 실행합니다. 실제 관리자 설치·제거, 실제 systemd 변경 및 로그아웃 검증은 실행하지 않습니다. 코드 리뷰는 NOT-READY이며 제거 범위를 벗어난 등록 변경 위험과 세 가지 주요 문제가 열려 있습니다.

## Q1. Use this command to verify each completed Unit? `PATH="$PWD/target/verify-rustup/toolchains/1.93.1-x86_64-unknown-linux-gnu/bin:$PATH" CARGO_HOME="$PWD/target/verify-cargo" CARGO_TARGET_DIR="$PWD/target/qualification-build" U1_PYTHON=target/u1-verify/bin/python bash scripts/verify-u2-l01.sh`

A. Approve
B. Request Changes

[Answer]: A
