# 구현 및 검증 결과

## 변경 파일

- `crates/u2-linux-agent/src/activity_collection.rs`: 공식 Garmin Personal API에 대한 TLS 전송, 토큰 발급, 목록·상세 조회, 페이지 및 총시간·응답 크기 제한, 오류 분류와 합성 테스트 12개.
- `crates/u2-linux-agent/Cargo.toml`, `Cargo.lock`: 인증정보를 프로세스 인자로 노출하지 않는 Rust TLS HTTP 전송을 위해 `reqwest` 0.12.28을 추가했다. 다른 #11 실행 제어 코드는 변경하지 않았다.
- `crates/u2-linux-agent/tests/garmin_live.rs`: 수동 opt-in 최소 실조회 테스트. 개인 응답과 식별자를 출력하지 않는다.
- `garmin-api-evidence.md`: 공식 계약 근거, 2026-12-26 실조회와 미확인 항목.

## 경계 및 결정

- `activity_collection::collect`는 키, 시작 offset 및 로컬 한도를 받아 메모리 결과를 반환한다. 현재 CLI·영속 저장·예약과 연결하지 않는다. 호출자는 결과가 개인 건강 자료라는 점을 고려해야 한다.
- TLS 검증을 사용하며 redirect를 따르지 않는다. 요청 제한·인증 거절·네트워크·서버·형식 오류를 구분하고 응답 본문과 키는 오류에 포함하지 않는다. 민감 header에 sensitive 속성을 설정한다.
- 상세 실패는 요약과 함께 결과에 남긴다. 제한·인증·시간·전송·크기 실패는 추가 상세 호출을 중단한다. 일부 실패나 빈 페이지 관찰은 완전한 원천 동기화의 보장이 아니며, 오류 시 next_offset을 영속 복구 커서로 사용하면 안 된다.
- 수정·삭제 감지, 원천의 안정적 페이지 순서와 한도는 미확인이다. #2의 종료 근거가 충분하다고 주장하지 않는다.

## 실행한 검증

- `cargo test --locked --offline -p garmin-training-agent --lib activity_collection::tests`: 12개 통과.
- `cargo clippy --locked --offline -p garmin-training-agent --lib -- -D warnings`: 통과.
- 허용된 실제 계정에서 `cargo test --locked --offline -p garmin-training-agent --test garmin_live -- --ignored`: 1개 통과. 키·토큰·응답·식별자는 출력하거나 저장하지 않았다. 정상 최소 조회만 입증한다.
- 변경 전후 `cargo test --locked --offline -p garmin-training-agent`: 동일한 기존 CLI 테스트 11개 실패, 종료 101. 변경 후 library 테스트는 56개 통과했다. 원인은 이 실행에서 확정하지 못했으며 전체 테스트 통과로 주장하지 않는다.

## 미검증 및 이탈

실제 Garmin의 다중 페이지 종료·정렬 안정성, 만료·철회 인증·호출 제한·중단, 수정·삭제 및 전체 지표는 검증하지 않았다. 네트워크 실패, 크기·시간 한도 등은 합성 전송 대역으로 검증했다. 실제 CLI 통합은 별도 수집 파이프라인 범위다. FR3, FR4, NFR3의 실환경 증거 GAP을 유지한다.

## 종료 상태 및 ID 처리 보완

- 빈 페이지는 `EndUnverified`로 표시하며 이미 발생한 상세 실패는 보존한다. 합성 회귀 검증으로 빈 페이지와 상세 실패 우선순위를 확인했다.
- 문자열 ID의 대소문자·선행 0·길이와 예약 문자 및 UTF-8 바이트를 보존하여 하나의 URL 세그먼트로 인코딩한다. 정확한 `.`·`..`는 URL 파서가 경로를 정규화하므로 안전하게 거절한다. 숫자 ID는 정확하게 표현 가능한 부호 없는 정수만 허용하며, 문자열 ID의 Garmin 측 허용 형식과 중간 서버의 디코딩은 미검증이다.
- 합성 잘못된 키와 bearer 토큰을 Garmin에 각각 한 번 전송해 두 경우 HTTP 401을 관측했다. 실제 만료·철회 및 429 등과 전체 오류 계약을 증명하지 않는다.
- 수집 단위 테스트 15개와 `cargo clippy --locked --offline -p garmin-training-agent --lib -- -D warnings`가 통과했다. 수정 이후 전체 Rust 테스트는 디스크 공간 부족(`No space left on device`)으로 빌드 중 종료 코드 101을 반환해 재검증하지 못했다. 샌드박스 밖 전체 Rust 테스트와 CLI 검증은 이 수정 이전 Build and Test에서 통과했다.
