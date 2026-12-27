# 요구사항별 단위 배정

이 표의 FR/NFR은 모두 `261226-personal-api-design`의 [요구사항](../requirements-analysis/requirements.md)이다. 기존 `261115-garmin-design`의 동일 번호와 다르며, 기존 83개 세부 기능의 배정은 [기존 매핑](../../../261115-garmin-design/inception/units-generation/unit-of-work-story-map.md)을 보존한다. User Stories는 이번 계획에서 생략되었다. 각 단위는 해당 요구사항의 자기 책임 부분과 타 단위 연결을 후속 상세 설계에서 다룬다.

| Requirement | Unit ID | Directory | 단위별 책임 |
|---|---|---|---|
| FR1 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | 각 단위의 개인용 범위와 기존 설계 영향 추적 |
| FR2 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | U2 원천 명세 조사와 필드 근거; U1 표현 계약; U3 소비 가능성 및 한계 |
| FR3 | U2 | u2-linux-agent | 개인 키·토큰 교환, 보호, 실패 및 재발급 설계 |
| FR4 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | U2 러닝·수영 조회와 기간 경계; U1 종목·불확실성 표현; U3 소비 경계 |
| FR5 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | U2 필드 출처·변환·최소화; U1 값과 부재 계약; U3 허용된 지표 소비 |
| FR6 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | U2 변경 감지·오류와 보존; U1 미확인 상태; U3 한계 고지 |
| FR7 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | U1 교환 계약; U2 로컬·Drive·GitHub 분석 및 저장; U3 소비·계획 |
| FR8 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | 각 단위의 기존 기능·NFR·계약 시험 영향과 증거 수준; 전체 결합 인수는 별도 |
| NFR1 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | 명세 사례, 실행 로그·전송, 워크플로 각각의 비밀·개인정보 최소화 |
| NFR2 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | 계약 변화·실행 실패·소비 한계와 복구 책임 |
| NFR3 | U1; U2; U3 | u1-exchange-spec; u2-linux-agent; u3-chatgpt-workflow | 요구사항 출처·문서 개정·합성 및 실환경 증거의 추적 |

## 단위 내부 설계·검증 흐름

- U1: 원천과 기존 교환 계약 대조 → 필드·버전·상태 표현 → 합성 정상·오류 사례 및 호환성 검증 계획.
- U2: 인증·목록·상세와 저장 경계 → 종목/필드 변환 및 장애 복구 → 합성 회귀와 별도 승인된 실제 연동 확인 계획.
- U3: 허용 정책 및 분석 자료 계약 → 목표·러닝 계획·승인·저장 흐름 → 합성 분기와 실제 클라이언트 지원 확인 계획.

교차 단위 FR은 표의 각 책임을 결합해 인수 기준을 충족한다. 단위별 합성 시험, 명세 대조, 실제 Garmin 조회, Drive/GitHub 실환경과 전체 사용자 흐름의 결과는 각각 기록한다. 현재 문서 배정은 실행 결과가 아니다. 대표 target은 [추적성](traceability.json)에 기록하며 전체 단위 배정은 이 표가 기준이다.
