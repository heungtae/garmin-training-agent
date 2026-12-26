# 기술 스택

- 교환 스키마 — JSON Schema Draft 2020-12, 계약 버전 `1.0.0`.
- 검증 — Python 표준 `unittest`, `jsonschema[format]==4.19.2`, 로컬 스키마 해석용 `referencing`. fixture 편집 도우미는 Python 구조적 패턴 매칭을 사용한다.
- 개발 환경 안내 — README의 Bun·Codex 기반 AI-DLC 부트스트랩. 제품 실행 환경과 별개다.
- U2 승인 목표 — Ubuntu 24.04 이상, Rust, 한국어 CLI. 대상 커밋에 Cargo lockfile이나 설치 바이너리가 없어 실제 빌드 조합의 호환성은 아직 검증 대상이다.
