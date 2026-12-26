# 기술 기준

근거는 승인된 [U2 L01 배정](../../../inception/units-generation/unit-of-work.md), [기술 스캔](../../../codekb/garmin-training-agent/technology-stack.md) 및 [C01](../../../inception/contract-design/contract-summary.md)이다.

- **Rust/Cargo:** 제품 실행 언어 및 workspace. `Cargo.lock`에 고정된 dependency만 사용한다. lockfile 없는 후보는 compatibility evidence 전까지 적격으로 주장하지 않는다.
- **U1 교환 계약:** JSON Schema Draft 2020-12, C01 1.0.0. U1 Python/unittest `jsonschema[format]==4.19.2` 및 `referencing` 검증 경로는 U1 preservation fixture에만 사용되며 제품 런타임을 강제하지 않는다.
- **실행 조건:** Ubuntu 24.04 이상, 일반 사용자 CLI. systemd 미사용. 이 조건은 spec target이지 현재 환경에서 실증됐다는 뜻이 아니다.
- **프로세스 소유 증거 구현체:** 아직 정하지 않는다. NFR Design은 Linux process handle/creation identity와 설치/시도 결속의 선택지를 비교하고, 확인/경합/교체 실패에서 fail-closed인 선택을 제안한다. 이 단계의 요구사항은 구현체 선택으로 약화되지 않는다.
- **시작 deadline:** 제품의 별도 사용자 설정 값이 아니라 confirmed spawn + 30초. 동률 경계와 성공 전 종료 규칙은 performance/reliability 요구사항에서 고정했다.
- **CLI library, daemon launcher 및 추가 OS service dependency:** 근거 있는 선택 전 미확정이며 설치 호환성 검증 후 고정한다. 예약 기능을 위한 systemd dependency는 포함하지 않는다.
