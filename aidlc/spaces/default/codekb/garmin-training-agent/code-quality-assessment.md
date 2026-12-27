# 코드 품질 및 검증 상태

- Rust에는 `#[test]` 단위·통합 시험과 feature-gated CLI fixture 테스트가 있고 Python에는 unittest 기반 구조·의미·정책·수치 사례가 있다. Garmin 실조회 시험은 ignored이며 명시적 opt-in이 필요하다.
- `scripts/verify-u2-l01.sh`는 fmt, Clippy, locked offline release build, Rust 및 U1 검증 명령을 포함한다. 이 조사에서는 빌드·테스트·실조회 명령을 실행하지 않았다.
- 이전 `verification/u2-l01-evidence.json`은 합성 검증 PASS와 실제 지원 Ubuntu 설치·수명주기 미적격, 실제 pidfd 권한 및 재사용 미검증을 구분한다. 현재 소스 전체의 최신 시험 결과로 대신 사용하지 않는다.
- 사용자 작성 GitHub CI 설정과 별도 수치 coverage 설정은 확인되지 않았다. `README.md`의 앱 소스 부재 설명은 현재 checkout과 다르다.
- 수집 반환 자료는 개인 원문일 수 있고, 현재 사용자에게 바로 실행되는 저장·게시 흐름이 없다. 타 서비스 연결, Garmin 원천 완전성 및 실환경 인증·실패 범위는 코드 조사만으로 입증할 수 없다.
