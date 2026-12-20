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

## 확인된 로컬 검증 호출

`src/u1_exchange/documents.py`의 `validate_document`는 UTF-8 JSON 입력을 정해진 크기·깊이 및 스키마로 제한하고 구조와 전체 문서 digest를 검증한다. `analysis.py`와 `projection.py`는 C03 완결성·개별 활동, C04 정책·동의 결속을 다루며 `plans.py`는 C05~C08의 계획·개정·처분·결과 근거를 대조한다. 이 호출들은 제품의 U1 문서 표면이다.

## R-05 참조 계약

`21ef58b` 등록 입력 명세에서 보호된 의도의 결속은 설치 인스턴스, 구성 ID, 확정 개정, 스케줄 ID, 작업 목적이다. 기존 목적 값은 `COLLECTION_SYNC`, `PLAN_CHECK`다. 지금 기준선에서는 해당 입력의 제품 호출 경계를 확인하지 못했다. Common/C01~C08 또는 U2 소유 등록부 형식을 이번 조사에서 수정하지 않았다.
