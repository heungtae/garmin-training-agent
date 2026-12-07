# 교환 계약과 호출 경계

| 식별자 | 문서 또는 참조 |
| --- | --- |
| C01, C02 | 릴리스 명세와 그 구조를 참조하는 C02 |
| C03 | 활동 분석 문서, 별도 허용된 `#/$defs/Detail` |
| C04 | 동의 및 타이밍 정책 |
| C05 | 훈련 계획 버전 |
| C06 | 승인 증거와 대상 digest |
| C07 | 계획 변경 요청 및 영향 |
| C08 | 관찰 상태 및 실행 결과 |

공통 URN 형식은 `urn:gta:contract:<이름>:1.0.0`이다. 테스트 호출점 `validator_for(identifier, registry=None)`은 기본 registry의 ID와 Detail fragment로 진입을 제한한다. `LLM_REQUEST`, `LLM_RESPONSE`, `EVALUATION`은 U2 소유다. 공개 HTTP API 또는 실제 Garmin 호출 구현은 확인되지 않았다.
