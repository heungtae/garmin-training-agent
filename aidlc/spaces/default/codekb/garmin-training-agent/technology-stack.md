# 기술 스택

- Cargo workspace, Rust 2024 edition, 지정된 toolchain 1.93.1, 최소 Rust 1.93.1.
- Rust 직접 의존성: libc 0.2.192, serde 1.0.230, serde_json 1.0.157, sha2 0.10.9, reqwest 0.12.28(blocking, rustls-tls). reqwest 및 Garmin 수집은 현재 미커밋 작업에 포함된다.
- Python 3의 `unittest`, `jsonschema[format]==4.19.2`, `rfc8785==0.1.4` 및 전이 의존 `referencing`.
- 데이터 교환: JSON Schema Draft 2020-12, C01~C08 로컬 등록부, 합성 fixture.
- Linux의 procfs·pidfd, Unix 소켓과 파일 권한을 사용하는 운영 경로가 있다. 지정된 Rust toolchain과 기록된 이전 테스트 호스트가 배포 적격성을 보증하지는 않는다.
