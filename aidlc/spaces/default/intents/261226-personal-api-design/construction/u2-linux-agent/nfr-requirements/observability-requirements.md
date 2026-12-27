# U2 관측·진단 요구사항 — Personal API 개정

## Sources

[functional-spec](../functional-design/functional-spec.md), [rules](../functional-design/rules.md), [requirements](../../../inception/requirements-analysis/requirements.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [technology-stack](../../../../../codekb/garmin-training-agent/technology-stack.md), [기존 관측 요구사항](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-requirements/observability-requirements.md). 상세 ID는 새 intent의 NFR이다.

| 상세 요구사항 | 판정 기준과 입력 | 환경·상태 |
|---|---|---|
| NFR1.6 | 합성 비밀·활동 원문·개인 식별자를 정상/오류·재시도·복구에 주입해 로그·오류·진단·검증 자료에 노출 0건 | 합성 실행, 미실행 |
| NFR2.14 | 각 실행의 성공·PARTIAL·오류, 인증·429·원천 불확실성·리비전 오류 및 로컬/Drive/GitHub 각각의 CONFIRMED·FAILED·UNKNOWN·CONFLICT를 구별해 한국어 CLI에서 표시 | 합성 각 상태와 종료/재시작, 미실행 |
| NFR2.15 | 복구·대기/예산의 유한 한도 도달 및 사용자 조치가 필요한 항목을 알리고, 실제로 확인하지 않은 원격 성공·삭제·원천 완전성을 기록하지 않는다 | 합성 유실·충돌·429·빈 페이지, 미실행 |
| NFR3.5 | 테스트마다 대상·조건/입력·기대 결과·근거·실행 환경·관측 결과·상태·미검증 사유를 분리해 남긴다. 합성 시험의 성공을 실환경 결과로 표시한 건수 0 | 문서 및 합성 결과 검사, 미실행 |

CLI·보호된 로컬 실행 기록을 기본으로 하며 새 원격 관제 서비스나 대시보드는 요구하지 않는다. 로그 보존기간과 안전한 저장 수단은 후속 설계에서 정하며 미설정을 자동 삭제 동의로 취급하지 않는다. 출처 지문과 버전은 데이터의 정확도나 서비스 가용성 보장이 아니다.
