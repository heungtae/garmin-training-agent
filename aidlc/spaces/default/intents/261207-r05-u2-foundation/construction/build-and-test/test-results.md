# 검증 결과

| 명령 | 종료 코드 | 실제 결과 |
|---|---|---|
| `cargo metadata --locked --offline --no-deps --format-version 1` | 0 | 워크스페이스 멤버 1개, 라이브러리 대상 1개, Rust 1.93.1, 직접 의존성 0개 |
| `cargo build --locked --offline --workspace` | 0 | 개발 프로필 빌드 성공 |
| `cargo test --locked --offline --package garmin-training-agent --lib` | 0 | 합성 테스트 11개 통과 |
| `cargo fmt --all -- --check` | 0 | 포맷 통과 |
| `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` | 0 | 모든 타깃 통과 |
| `git diff --check` | 0 | 공백 오류 없음 |

보존된 #9 가상 환경의 Python으로 아래 명령을 현재 워크트리에서 실행했습니다. 모두 종료 코드 0입니다. 상대 경로로 실행한 인터프리터가 `sys.prefix`, `sys.exec_prefix` 경고를 출력했습니다.

| Python 인자 | 통과 |
|---|---:|
| `-B -m unittest discover -s tests/u1` | 18 |
| `-B -m unittest discover -s tests/u1_exchange` | 43 |
| `-B -m unittest discover -s tests/u1 -p check_preserved_contracts.py` | 5 |

합성 테스트는 설치 토큰 표현, 관측 불일치와 누락, 원본 참조 범위 대조, 확인 누락, 요청 ID와 목적 불일치, 범위 확대, 별칭, 미해석 참조와 빈 범위를 검증했습니다.
