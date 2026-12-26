# #11 상호작용 설계의 확인 근거

[기존 스토리 계획 답변](../user-stories/user-stories-questions.md)으로 한 사용자와 두 사용자 흐름이 확정됐다. [요구사항 변경 답변](../requirements-analysis/requirements-analysis-questions.md)과 [스토리 2차 수정본 승인 원문](../user-stories/background-user-stories-approval-revision-2.md)으로 수동 시작·중지·기본 제거의 범위와 인수 조건이 정해졌다. 이 화면 초안을 위해 추가 답변이 필요한 항목은 없었다.

- 한국어 CLI로 설치·초기화·백그라운드 시작과 중지·제거를 표현한다. 예약·로그아웃·부팅·절전 복귀의 대체 방식은 후속 요구에 남긴다.
- 터미널의 상태와 영향 범위, 확인 동작을 텍스트로 설계한다. 접근성은 실제 터미널 검증이 필요하다.
- 기존 도움말의 명령 구조를 참고한다. 백그라운드 시작·중지 진입점과 준비·종료 관측 수단, CLI 종료 값은 작업을 수행할 후속 설계에서 확정한다.
