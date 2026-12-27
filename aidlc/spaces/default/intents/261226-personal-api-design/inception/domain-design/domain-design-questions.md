# 도메인 설계의 기존 결정

## Q1. 기존 컴포넌트 경계는 어떻게 유지하나요?

A. 기존 8개 책임을 유지하고 Garmin Personal API 변경에 따른 영향만 반영한다.
B. 수집·저장·분석을 하나의 컴포넌트로 통합한다.
C. 아직 정하지 않았다.
X. Other (please specify)

[Answer]: A. 운영 제어(OperationControl), 연결·공유 정책(DataAccessPolicy), 운동 수집(ActivityCollection), 분석 자료·저장소 게시(AnalysisPublication), 목표·계획 작성(CoachingWorkflow), 계획 수신·승인 검증(PlanAdmission), LLM 평가(PlanEvaluation), Calendar 게시(CalendarDelivery)의 8개 책임으로 분리한다.

위 답변은 기존 승인 설계 `261115-garmin-design/inception/domain-design/domain-design-questions.md`의 Q1에서 재사용한다.

## Q2. Garmin의 보장과 운동 범위는 어떻게 다루나요?

A. Personal API의 변경 가능성을 반영하고 러닝·수영을 우선한다.
B. Garmin의 지속적 고정 보장을 전제로 한다.
C. 아직 정하지 않았다.
X. Other (please specify)

[Answer]: 1, 2, 3 은 검증 내용에서 삭제 가민의 정보 제공은 계약된 내용이 아니라 항상 변경 가능성을 놓고 가민의 api 갱신이 발생했을때 같이 수정하는 방법으로 대응해야 해. 4. 는 러닝, 수영만 진행하고 다른 운동은 향후 후보로 추가하고 개발할 것.
