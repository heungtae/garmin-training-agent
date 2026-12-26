# #11 전달 검증

[인도 계획](../../../inception/delivery-planning/bolt-plan.md), [NFR traceability](../nfr-design/traceability.json)와 [C01 계약](../../../inception/contract-design/contract-summary.md)에 따른다.

| Stage | Gate/evidence |
|---|---|
| Source validation | 고정 Rust toolchain, 포맷, lint, unit/integration 결과 |
| Contract validation | C01 1.0.0 로컬 manifest/schema/fixture strict parse 및 release digest 검증; U1 preserved-contract 확인과 U2 소비 적격성은 별도 증거 |
| Process lifecycle | 합성 시험에서 attempt-bound readiness, 30초 기한, CLI 재시작 뒤 boot/PID-starttime/executable identity 재대조, pidfd signal, stop 정상 종료와 부재 조건 검증 |
| Removal safety | 미시작·실행 중·불명 상태 각각에서 기본 제거 판정과 자료 보존 비교 |
| Environment qualification | 합성 시험, 실제 지원 Ubuntu 시험, 미실행/미검증을 분리하고 OS/버전/아키텍처/권한/명령/한계 기록 (NFR11.5) |
| Delivery | 요구사항 및 테스트 증거를 개별 PR에 연결; 운영 환경/호스트 변경은 이번 작업 범위에서 실행하지 않음 |

제품 설치는 일반 사용자 권한의 로컬 프로그램이다. systemd service/timer 설치·검증, boot/logout/wake 자동 시작 검증은 pipeline에 포함하지 않으며 후속 요구로 남긴다.
