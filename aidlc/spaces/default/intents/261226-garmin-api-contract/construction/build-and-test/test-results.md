# 테스트 결과

## 실행 결과

| 확인 | 결과 | 범위 및 한계 |
|---|---|---|
| `cargo build --locked --offline -p garmin-training-agent` | 종료 0 | 빌드 성공 |
| `cargo test --locked -p garmin-training-agent --lib activity_collection::tests` | 종료 0, 12 통과 | 합성 단위 시험 |
| `cargo test --locked --offline -p garmin-training-agent` | 샌드박스 내부 종료 101 | 변경 전후 CLI 16개 중 11개 실패; `Unknown`, `Readiness`, 경합 및 파일 부재 사례 |
| `cargo test --locked --offline -p garmin-training-agent --test cli` | 샌드박스 밖 종료 0, 16 통과 | 동일 프로세스 시험; 실제 Ubuntu 전체 적격성은 아님 |
| `cargo test --locked --offline -p garmin-training-agent` | 샌드박스 밖 종료 0 | 전체 기본 Rust 테스트 통과, 실연동 시험은 기본 실행에서 1개 ignored |
| 구현 단계 기록: 실제 Garmin opt-in 시험 | 1개 통과 | 토큰·목록·상세 최소 정상 경로만 입증, 건강 데이터와 키는 기록하지 않음 |

프레임워크에서 라인 커버리지 보고서를 산출하지 않았고 별도 수치 목표는 없다. 상세 실패와 열려 있는 요구사항은 [요약](build-and-test-summary.md)과 [추적](cross-unit-traceability.md)을 따른다.

## 수정 후 재검증

- `cargo build --locked --offline -p garmin-training-agent`: 종료 0.
- `cargo test --locked -p garmin-training-agent --lib activity_collection::tests`: 종료 0, 합성 시험 15개 통과.
- `cargo test --locked --offline -p garmin-training-agent`: 샌드박스 밖 종료 0. 라이브러리 59개 및 CLI 16개를 포함한 기본 시험 통과; 실제 Garmin opt-in 시험 1개는 이 실행에서 제외됐다.
- 수정 단계에서는 디스크 부족으로 전체 테스트가 실패했으나 위 재실행은 성공했다. 실 Garmin 정상 최소 조회는 이전 구현 단계의 별도 실행이며 수정 후 재실행하지 않았다.
- 빈 페이지를 `EndUnverified`로 표시하고 문자열 ID를 경로 인코딩한다. 페이지 종료·정렬 보장, 수정·삭제 및 실제 제한은 미확인이다.

## Loop-Back Log

### Loop-back 1 — 2026-12-26

- Diagnosis: FR3의 종료 불확실성이 결과 타입에 완전히 드러나지 않고, 외부 ID 형식이 기존 요구사항보다 좁다. FR4와 NFR3의 공식 계약 및 실환경 근거도 미확인이다.
- Root-cause stage: code-generation 및 외부 Garmin 계약 증거.
- Planned fix: 빈 페이지를 미확인 상태로 표시하고 외부 ID를 안전하게 보존·인코딩하는 회귀 테스트와 구현을 보완한다. 공식 문서 및 안전한 실증으로 남은 항목을 조사하되 입증되지 않은 것은 차단 상태로 유지한다.
- Estimated impact: 기존 수집 모듈·테스트·근거 문서의 국소 변경으로 수 시간 내외, 추가 금전 비용 없음 예상. 외부 API 계약이 제공하지 않는 증거는 조사만으로 해소되지 않을 수 있다.
