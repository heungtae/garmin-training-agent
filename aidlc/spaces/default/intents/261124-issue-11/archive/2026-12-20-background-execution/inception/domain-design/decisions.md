# #11 아키텍처 결정 기록

## ADR-001 · 승인된 U2 경계의 적용 범위 표시

- **Context** — #11은 FR1.1 설치 수명주기와 승인된 7개 소유 모듈 및 어댑터 경계를 구현하는 작업이다. [요구사항](../requirements-analysis/requirements.md)과 [사용자 스토리](../user-stories/stories.md)가 범위를 정의한다.
- **Decision** — [U2-L01](../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/logical-components.md#u2-l01)의 소유권과 의존 방향, 병합 U1 교환 계약을 적용한다. 승인 답변 A에 따라 구성표에 #11과 후속 범위를 함께 표시한다.
- **Consequences** — 검토자가 구현 변경과 예정된 기능을 같은 경계에서 대조할 수 있다. 구성표의 각 행은 승인 원문과 일치해야 한다.
- **Alternatives Rejected** — #11 경계만 본문에 두고 나머지를 원문으로 연결하는 문서 구성은 승인된 선택 A에 따라 채택하지 않았다. 컴포넌트 분해나 계약에 새 결정은 없다.

