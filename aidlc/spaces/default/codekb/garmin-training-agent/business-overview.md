# 업무 개요

개인 Garmin 운동 데이터를 활용하고 개인 GitHub·Google Drive에 저장해 분석하며, 계획 검토와 일정 전달을 지원하려는 프로젝트다. `docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`는 초기 요구사항을 기술하며 현재 사용자 범위 변경은 별도의 설계 갱신 대상이다.

현재 checkout의 구현은 Rust CLI와 수집 경계, Python U1 교환 검증의 일부다. Garmin 수집 경계는 실제 저장·분석 게시·스케줄 경로와 연결되지 않았다. 코드가 존재한다는 사실과 기능 적격성은 별개다. ChatGPT와 Drive의 현재 도구 지원 및 계정별 권한은 소스 조사로 입증되지 않는다.
