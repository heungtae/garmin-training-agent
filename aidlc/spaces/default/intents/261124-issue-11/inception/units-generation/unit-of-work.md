# Garmin #11 작업 단위

| Unit ID | Directory | 종류 | 배포 | 상대 복잡도 |
|---|---|---|---|---|
| U2 | u2-linux-agent | service | Ubuntu 24.04 이상 한 PC에 독립 설치 | M |

U2의 L01 범위에서 [컴포넌트](../domain-design/components.md)와 [결정 기록](../domain-design/decisions.md)에 명시된 7개 원 소유 모듈과 어댑터 경계를 Rust 워크스페이스에 반영한다. OperationControl에서 한국어 CLI 설치·초기화, 일반 사용자의 백그라운드 프로세스 수동 시작·중지 및 기본 제거를 제공한다. #11은 systemd 서비스·타이머를 등록하거나 그 등록·중단을 Ubuntu systemd에서 검증하지 않는다. 제거는 확인된 신규 실행 범위를 차단하고 진행 중 작업·미확인 효과·기존 자료를 보존한다. 데이터 삭제에는 별도 영향 확인과 소유자 결과가 필요하다.

[요구사항](../requirements-analysis/requirements.md)의 FR1.1, NFR1, NFR5, NFR11을 [사용자 스토리](../user-stories/stories.md)의 AC 12개로 구현한다. 실패 테스트를 먼저 작성하고 변경된 Rust 코드에 포매터와 린트를 적용한다. 호환성이 확인된 의존성만 고정하고, 합성 검증과 실환경 검증을 구분한다. 실제 환경 조건을 충족하지 못한 항목은 미검증으로 기록한다.

병합된 #8의 U1 계약과 승인 설계를 보존한다. 후속 U2 기능이나 별도 패키징 단위는 이 배정 범위에 포함되지 않는다. 검증과 리뷰 결과는 #11의 개별 PR에 연결한다.
