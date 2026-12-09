# 업무 개요

## 현재 기준 커밋 확인

과거 스캔 기록은 아래에 보존한다. 이번 범위 지정 스캔에서 확인한 현재 SRS의 INS-001·INS-008은 Rust/Linux 설치 수명주기와 CLI 운영을 요구한다. 기준 커밋에 U2 Cargo 작업 공간이 없으며 #11 보존 작업 트리가 별도 참조다.

Garmin Training Agent는 활동 자료의 분석, 훈련 계획의 승인 및 후속 전달을 목표로 한다. 현재 실행 가능한 결과는 #8이 병합한 공통 교환 문서 규격과 합성 구조 검증이다. 사용자 활동 수집, 외부 분석, 계획 실행은 요구사항 및 승인 설계에 기록되어 있다. 교환 문서 검증을 구현할 #9의 시작점은 이 구조 검증이며, 대상은 엄격한 JSON 읽기, 문서 전체 JCS 해시 및 GTA-NUMERIC-1 의미 검증이다.

근거는 `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`, `spec/u1/registry.json`, `tests/u1/test_contract_cases.py`다.
