# 기술 기준

승인된 [기술 결정](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-requirements/tech-stack-decisions.md)과 [기술 후보·검증 요구](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/nfr-design-questions.md)를 유지한다. L01은 Rust 설치형과 한국어 CLI, Ubuntu 24.04 이상, 비-root 실행과 승인된 OS 관리 경계를 적용한다. 사용하는 후보만 실제 호환 검증 후 Rust 도구 체인과 의존성 그래프를 고정한다. 후속 기능용 후보를 설치·활성화하거나 미검증 버전 대체를 설계 승인으로 처리하지 않는다.
