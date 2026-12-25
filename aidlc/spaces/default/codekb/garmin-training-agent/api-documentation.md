# 인터페이스

| 인터페이스 | 확인된 교환 경계 |
|---|---|
| C01·C02 | 계약 릴리스 목록과 이를 참조하는 별칭 스키마 |
| C03 | 분석 스냅샷과 Detail 프래그먼트 |
| C04·C05 | 정책 및 훈련 계획 |
| C06·C07·C08 | 승인 선언, 교체 요청, 작업 영수증 |
| LLM_REQUEST·LLM_RESPONSE·EVALUATION | U2의 LLM 요청·응답·평가 보존 형식 |

`tests/u1/u1_validation.py`의 `fixed_registry()`, `preserved_u2_registry()`, `validator_for()`는 테스트 내부 인터페이스다. HTTP 서버, 설치·제거 CLI, systemd 단위 발행·검증 API 구현은 현재 조사에서 확인되지 않았다.
