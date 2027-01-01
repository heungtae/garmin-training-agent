# 논리 구성요소

입력: [성능 요구사항](../nfr-requirements/performance-requirements.md), [보안 요구사항](../nfr-requirements/security-requirements.md), [확장성 요구사항](../nfr-requirements/scalability-requirements.md), [신뢰성 요구사항](../nfr-requirements/reliability-requirements.md), [관측 요구사항](../nfr-requirements/observability-requirements.md), [기술 선택](../nfr-requirements/tech-stack-decisions.md). 이번 작업에 기능 설계 산출물은 없으며 제품 구현을 가정하지 않는다.

| 논리 경계 | 역할 | 고장 범위 |
|---|---|---|
| 합성 시험 관리 | 예산 확인·단일 작업·상태 관리 | 후속 시험 중단 |
| 연결된 Drive 도구 | 프로필·목록·선택된 합성 파일 조작 | 접근 불가 또는 결과 미확인 |
| 비교 및 정제 | 바이트 완전성 확인·민감 출력 제거 | 해당 결과 판정 불가 |
| 근거 문서 | 출처와 일시·결과·한계 보존 | 기록 실패 시 완료 주장 보류 |

텍스트 흐름: 시험 관리가 합성 대상과 예산을 확인하고 연결 도구에 요청한다. 비교·정제 경계가 관측값을 판단한 후 근거 문서에 결과와 제약을 남긴다. 신뢰할 정책·승인을 확인할 수 없는 실제 전송은 시작하지 않는다. 이는 설계상 책임 구분이며 해당 구현이나 플랫폼 지원을 뜻하지 않는다. [NFR1.2, NFR2.1, NFR4.3, NFR4.4, NFR5.5]
