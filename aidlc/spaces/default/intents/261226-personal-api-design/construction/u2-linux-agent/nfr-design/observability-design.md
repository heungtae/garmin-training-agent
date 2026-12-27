# U2 관측·진단 설계 — Personal API 개정

## Sources

[observability-requirements](../nfr-requirements/observability-requirements.md), [reliability-requirements](../nfr-requirements/reliability-requirements.md), [functional-spec](../functional-design/functional-spec.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [기존 관측 설계](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/observability-design.md). 이 문서의 NFR ID는 새 intent에 속한다.

## 상태·증거

**NFR1.6:** 구조화 로컬 실행 기록과 한국어 CLI는 원인 코드, 단계, 비민감 실행 참조, 확인 시점과 조치만 노출한다. 합성 키·토큰·원문·식별자 노출 0을 음성 시험한다. 원격 body와 인증 헤더는 오류에 복사하지 않는다.

**NFR2.14~2.15:** 실행의 SUCCESS·PARTIAL·오류 및 인증·429·sourceRevision 오류·원천 미확인을 구별한다. 로컬, Drive, GitHub의 CONFIRMED·FAILED·UNKNOWN·CONFLICT는 각각 표시하며 불명확한 성공·삭제·완전성을 쓰지 않는다. 대기/호출 예산 소진과 사용자 조치 필요를 알린다. 로컬 모니터링 및 상태 출력이 기본이며 새 상시 원격 대시보드나 공급자 SLO는 가정하지 않는다. 로그 보존기간 및 실제 저장 수단은 미정이다.

**NFR3.5~3.6:** 검증 증거에 대상·입력/조건·기대·근거·환경·결과·상태와 미검증 사유, 구현·도구 버전을 기록한다. 명세 관찰, 합성 대역 및 실제 계정 결과는 분리한다. 실제 값이나 사용자 식별자를 증거로 남기지 않는다. Garmin 명세 변경 감지 주기 및 운영 담당은 미정이다.

| 검증 조건 | 기대 결과 | 환경·상태 |
|---|---|---|
| 합성 비밀·활동값·식별자를 정상/실패/재시도/복구에 주입 | 출력·진단·증거의 민감 값 노출 0 | 격리 로그 검사; 미실행 |
| 429, 빈 페이지, 저장 유실, 충돌, 리비전 오류 | 정확한 단계·대상 상태와 조치를 한국어로 분리 표시 | 합성 대역 및 CLI; 미실행 |
| Swagger 관찰·합성 시험·승인된 실제 계정 확인의 기록 비교 | 근거와 실행 환경·상태 혼합 0 | 문서 및 합성 증거; 미실행 |
