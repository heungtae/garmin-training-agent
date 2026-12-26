# API와 교환 인터페이스

| 식별자 | 계약 의미 |
|---|---|
| C01 / C02 | U2 / U3가 받는 공유 명세 배포 문서. C02는 C01 참조 |
| C03 | 분석 스냅샷과 Detail 자료 |
| C04 | 공유 정책 표현 |
| C05 | 버전별 계획 문서 |
| C06 | 승인 선언과 근거 위치. 독립 검증 필요 |
| C07 | 폐기·교체·게시 취소 요청 |
| C08 | 처리·게시 결과 기록 |
| LLM_REQUEST / LLM_RESPONSE / EVALUATION | U2 소유 평가 요청·응답·결과의 보존 구조 |

식별자는 `urn:gta:contract:<name>:1.0.0` 형태다. 기본 레지스트리에서 추가 허용하는 조각은 `urn:gta:contract:C03:1.0.0#/$defs/Detail`이다. `validator_for(identifier, registry=None)`는 잘못된 버전이나 미등록 식별자를 거절한다.

이 커밋에서 입증되는 API 표면은 교환 문서와 로컬 테스트 함수다. 외부 HTTP 클라이언트 및 권한, 서비스의 실제 응답 형식, CLI 계약은 별도의 제품 구현과 검증에 속한다.
