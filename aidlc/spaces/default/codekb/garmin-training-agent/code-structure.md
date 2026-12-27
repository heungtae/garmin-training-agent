# 코드 구조

| 위치 | 역할 |
|---|---|
| `crates/u2-linux-agent/src/main.rs` | Ubuntu 설치·초기화·worker 시작/중지·제거 CLI. |
| `crates/u2-linux-agent/src/activity_collection.rs` | 미커밋 Garmin Personal API 읽기 경계·합성 단위 시험. |
| `crates/u2-linux-agent/src/operation_control/` | 호스트·설치 경로, 프로세스 신원과 실행·중지 제어. |
| `crates/u2-linux-agent/src/contract_consumer.rs` | 로컬 C01 release manifest와 고정 스키마·fixture digest 검증. |
| `crates/u2-linux-agent/src/registration_inputs.rs` | 등록 입력의 보호 상태·대상 일치 판단. 운영 경계 부재 시 Hold. |
| `crates/u2-linux-agent/src/{analysis_publication,calendar_delivery,data_access_policy,plan_admission,plan_evaluation}.rs` | 실제 어댑터가 아닌 향후 원 소유 경계 주석. |
| `src/u1_exchange/` | 문서·수치·기간·C03 분석·C04 정책·C05~C08 의미 검증. |
| `spec/u1/` | JSON Schema와 로컬 등록부. |
| `tests/`, `crates/u2-linux-agent/tests/` | 합성 구조·의미·운영 테스트 및 opt-in Garmin 실조회 테스트. |
| `scripts/verify-u2-l01.sh`, `verification/u2-l01-evidence.json` | 명시된 검증 절차와 이전 합성/실환경 구분 근거. |
