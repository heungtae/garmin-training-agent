# #11 작업 배정

한 명의 AI 개발 담당 역할인 `aidlc-developer-agent`가 [U2 L01 전체](../units-generation/unit-of-work.md)를 구현한다. 이번 범위는 단위가 하나이므로 작업을 병렬로 나누지 않고 순차 진행한다.

| Bolt | 단위 | 담당 mob (함께 한 번의 납품 흐름을 맡는 팀) | 협업 및 검토 |
|---|---|---|---|
| Bolt 1 — U2 L01 | U2 `u2-linux-agent` | `aidlc-developer-agent` | 변경 요구사항의 Functional Design/NFR/Code Generation·Build and Test 독립 리뷰를 수행하고, 증거를 #11 개별 PR에 연결한다. |

## 재검토 책임

- Functional Design과 NFR 요구/설계 담당은 변경된 요구사항과 리뷰 브리프에 나열된 후속 산출물을 재검토하고, 각 단계 독립 리뷰에서 새 범위와 미결 상태를 확인한다.
- 개발 담당은 Code Generation 전에 영향 범위와 테스트 기준선을 확인한다. Code Generation 및 Build and Test 리뷰에서 12 AC, C01 보존, 중지/제거/데이터 보존, 상태 불명 보류 및 실환경 증거를 재검토한다.
- Delivery Planning 산출물·리뷰는 이 경로를 유지한다. 실제 담당자가 다르면 포트폴리오 감독자와의 인도 전에 이 배정을 갱신한다.

공유 계약 변경은 포트폴리오 감독자에게 먼저 제안한다. merge/issue close는 이 작업 배정에 포함하지 않는다.
