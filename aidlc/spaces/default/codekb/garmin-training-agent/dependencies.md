# 의존관계

| 소비자 | 의존성 | 관찰된 용도 |
|---|---|---|
| Rust 수집 경계 | reqwest, rustls, serde_json | Garmin HTTPS 호출과 JSON 응답 처리 |
| Rust 운영 제어 | libc, 표준 라이브러리 | 파일·프로세스·pidfd·권한 처리 |
| Rust 계약 소비 | serde, serde_json, sha2 | 로컬 release/계약 파일 구조와 digest 확인 |
| Python 교환 검증 | jsonschema, referencing, rfc8785 | 등록 스키마·문서 형식과 canonicalization 검증 |
| 합성 테스트 | Rust test, Python unittest | 데이터·정책·운영 실패 및 경계 검증 |

`Cargo.lock`과 직접 의존성은 고정돼 있으나 현재 reqwest 및 lock 변경은 미커밋이다. 스키마 등록부는 로컬 참조를 사용하며 외부 저장소·Calendar·LLM에 대한 제품 어댑터는 확인되지 않았다. Rust와 Python 검증기의 실제 통합 경로는 코드상 확인되지 않았다.
