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

## R-05 운영 호출 경계

제품 요구사항 INS-008은 CLI로 설치 및 운영 절차를 완료할 수 있어야 한다고 규정한다. #15 등록과 #11 확인된 제거의 구체 명령, 소유 근거 형식 및 API 호환성은 이번 조사 경로에서 확인되지 않았다.
