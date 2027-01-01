# 확장성 설계

입력: [확장성 요구사항](../nfr-requirements/scalability-requirements.md), [성능 요구사항](../nfr-requirements/performance-requirements.md).

합성 시험은 단일 실행과 단일 부작용 작업만 허용하고, 미확인 작업이 있으면 후속 쓰기를 차단한다. 여러 페이지나 응답 잘림이 있으면 보인 범위만 기록하고 전체 목록이라 하지 않는다. 한도를 넘는 목록 탐색을 하지 않으며 클라우드 확장, 대기열 및 서비스 처리량 목표는 도입하지 않는다. [NFR4.4, NFR5.3]
