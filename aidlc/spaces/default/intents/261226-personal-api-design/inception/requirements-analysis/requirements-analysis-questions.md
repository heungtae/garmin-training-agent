# 要求사항의 기존 결정

## Q1. Garmin 정보의 변경과 운동 종목 범위를 어떻게 다루나요?

A. 제공 정보는 변경 가능하므로 API 갱신에 맞춰 대응하고 러닝·수영을 우선한다.
B. 모든 종목의 고정 API 계약을 전제로 한다.
C. 아직 정하지 않았다.
X. Other (please specify)

[Answer]: 1, 2, 3 은 검증 내용에서 삭제 가민의 정보 제공은 계약된 내용이 아니라 항상 변경 가능성을 놓고 가민의 api 갱신이 발생했을때 같이 수정하는 방법으로 대응해야 해. 4. 는 러닝, 수영만 진행하고 다른 운동은 향후 후보로 추가하고 개발할 것.

## Q2. 작업의 대상과 산출물은 무엇인가요?

A. 개인 Garmin Personal API의 정보를 개인 Google Drive·GitHub에 저장·분석하도록 전체 설계와 검증 계획을 갱신한다.
B. 다중 사용자 상용 서비스와 별도 Garmin 사업 계약을 설계한다.
C. 아직 정하지 않았다.
X. Other (please specify)

[Answer]: 이번 프로젝트는 garmmin의 personal api 를 사용해서 데이터를 수집하고 개인 google drive, github 에 저장하고 데이터를 분석해 가는 방향으로 설정한 겅야. 즉 garmin과 어떠한 계약도 되지 않은 프로젝트야. parsonal api swagger docs에서 최대한 정보를 읽어 설계에 포함하도록 하고 전체 설계서의 검증 계획에 업데이트 하도록해.
