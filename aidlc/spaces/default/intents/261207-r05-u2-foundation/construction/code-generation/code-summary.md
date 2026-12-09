# U2 기반 구현 및 확인 결과

## 구현과 파일 소유권

| 경로 | 역할 및 원본 |
|---|---|
| `Cargo.toml`, `rust-toolchain.toml`, `crates/u2-linux-agent/Cargo.toml` | #11의 루트 workspace, 단일 패키지 및 Rust 1.93.1 설정 |
| `Cargo.lock` | 이 기반 구성에서 오프라인으로 생성한 잠금 파일 |
| `crates/u2-linux-agent/src/lib.rs` | 두 기반 모듈을 연결하는 라이브러리 진입점 |
| `crates/u2-linux-agent/src/installation_identity.rs` | #11 `operation_control/installation.rs`의 토큰 표현 및 관측값 대조, 합성 단위 테스트 |
| `crates/u2-linux-agent/src/confirmed_removal_request.rs` | #11 `operation_control.rs`의 확인 범위 대조 원칙을 적용한 내부 판정 및 합성 단위 테스트 |

설치 파일 토큰은 장치, inode, 변경 시각 초 및 나노초의 관측 값입니다. 동일성 비교는 장기 설치 소유권을 판정하지 않습니다. 제거 확인에서는 요청 식별자와 `UNINSTALL` 목적, 빈 집합 여부, 원본 참조 집합의 정확한 일치, 전체 참조의 해석 성공을 각각 검사합니다. 참조 해석은 호출자가 제공합니다. 원본 집합에 서로 다른 별칭을 사용하면 해석 결과가 같아도 미확인입니다.

## 검증 결과

| 명령 | 결과 |
|---|---|
| `cargo metadata --locked --offline --no-deps --format-version 1` | 성공. 테스트 가능한 단일 라이브러리 멤버, 외부 Cargo 의존성 0 |
| `cargo test --locked --offline --package garmin-training-agent --lib --no-run` | 성공. 합성 테스트 작성 전 라이브러리 하네스 컴파일 |
| `cargo test --locked --offline --package garmin-training-agent --lib` | 합성 단위 테스트 11개 통과 |
| `cargo fmt --all -- --check` | 통과 |
| `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` | 통과 |
| `cargo test --locked --offline --workspace` | 합성 단위 테스트 11개 통과, 문서 테스트 0개 |
| `git diff --check` | 통과 |

기존 U1 검증은 보존된 #9의 테스트 가상 환경 Python으로, 작업 트리 현재 소스를 대상으로 변경 전후에 실행했습니다. 명령은 각각 `python3 -B -m unittest discover -s tests/u1`, `python3 -B -m unittest discover -s tests/u1_exchange`, `python3 -B -m unittest discover -s tests/u1 -p check_preserved_contracts.py`이며 변경 전후 동일하게 각각 18개, 43개, 5개가 통과했습니다. 초기 시스템 Python에서는 U1 형식 검사 2건 및 U1 교환의 `rfc8785` 모듈 가져오기가 실패했고, 오프라인 uv 캐시에는 필요한 고정 버전이 없었습니다. 기존 #9 환경 사용으로 해결했으며 패키지를 설치하지 않았습니다.

## 독립 검토 R-01 반영

`validate_confirmed_removal_request` API 문서에 호출자 `WorkRef`의 정렬·동등성이 원본 참조 식별을 보존해야 한다는 전제를 명시했습니다. 해석된 대상이나 정규화된 값으로 원본 참조를 대체할 수 없으며, 해석 콜백은 성공 여부만 제공합니다. 검증 로직 변경 없이 잠금 오프라인 단위 테스트 11개, 포맷 검사, 모든 타깃에 대한 Clippy 경고 검사와 `git diff --check`를 통과했습니다.

## 동등성 및 남은 의존성

보존된 #11의 설치 토큰과 고정 예약 상태 배열에는 승인된 R-05 확인이 요구하는 요청 ID 및 목적과 같은 요청에 결합된 원본 대상 참조 집합과 확인 범위가 없습니다. 동등성은 **미확인**이며 자동 변환과 공용 스키마 변경은 없었습니다.

#12의 보호된 등록 의도, #14의 확정 설정 개정, #15의 실제 등록 소유 근거는 후속 통합 입력입니다. 이들의 실제 계약 호환성은 미검증입니다. CLI 제거 실행, Ubuntu 관리자 호스트 및 systemd 변경, 등록 소유 증명은 이 단계에서 실행하지 않았습니다. 작성한 합성 테스트는 모두 실행했습니다.
