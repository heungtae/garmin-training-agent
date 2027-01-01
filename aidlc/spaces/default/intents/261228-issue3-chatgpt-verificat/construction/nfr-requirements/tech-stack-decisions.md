# 기술 선택

기준: [요구사항](../../inception/requirements-analysis/requirements.md), [기술 스택](../../../../codekb/garmin-training-agent/technology-stack.md).

- NFR5.5: 현재 연결된 Google Drive 도구와 로컬 Python 표준 기능을 이용해 가능한 검증을 수행한다. 도구 노출과 실제 권한은 구분한다. 기존 Rust·Python 스택은 유지하며 신규 서버·별도 MCP·AWS 배포를 전제하지 않는다.
- NFR3.3: 파일의 전체 바이트나 원격 버전이 도구로 노출되지 않으면 해당 기능은 판정 불가로 기록한다. 미지원 도구를 임의의 권한 상승이나 사용자 수동 확인으로 대체하지 않는다.
