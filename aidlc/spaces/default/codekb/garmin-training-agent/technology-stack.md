# 기술 구성

| 상태 | 기술 | 근거 |
|---|---|---|
| 제품 요구 | Rust, Linux | 요구사항 DEC-001·002. 제품 매니페스트 및 버전은 소스에서 확인되지 않는다. |
| 계약 | JSON Schema Draft 2020-12, URN 버전 1.0.0 | `spec/u1/*.schema.json`과 두 레지스트리 |
| 검증 | Python, `unittest`, `jsonschema[format]==4.19.2`, `referencing` | `tests/u1/requirements.txt` 및 검증 코드 |
| 배정 범위 | systemd timer 및 oneshot | R-05 배정의 운영 대상. 이 소스 범위에 단위 파일과 호출 구현은 없다. |
