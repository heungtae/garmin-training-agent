# U2 기술 결정 및 검증 범위 — Personal API 개정

## Sources

[functional-spec](../functional-design/functional-spec.md), [rules](../functional-design/rules.md), [requirements](../../../inception/requirements-analysis/requirements.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [technology-stack](../../../../../codekb/garmin-training-agent/technology-stack.md), [기존 기술 결정](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-requirements/tech-stack-decisions.md). 현재 intent NFR1~3과 기존 `261115-garmin-design` NFR1~11은 서로 다른 식별자다. 기존 기술 결정·미선정 조건을 유지하면서 Garmin 관련 전제만 갱신한다.

| 상세 요구사항 | 결정과 대안·영향 | 검증과 상태 |
|---|---|---|
| NFR2.16 | 한 사용자 Linux Rust 설치형 프로그램, 로컬 작업과 버전된 JSON 교환을 유지한다. 별도 상시 서버·새 클라우드 없이 U1의 JSON Schema Draft 2020-12와 고정 registry를 소비한다. 대안인 공유 DB/원격 직접 실행은 승인된 소유·실행 경계를 바꾼다 | 기존 1.0과 2.0 초안 버전 충돌·합성 사례 및 실제 대상 호환, 미실행 |
| NFR1.7 | 개인 Garmin Personal API 키와 bearer를 보호된 비밀 참조로 사용한다. 평문 설정이나 요청/응답 본문 로그는 대안으로 채택하지 않는다. 구체 보관 수단은 후속 적격성 확인 | 합성 비밀·리다이렉트·접근 권한, 미실행 |
| NFR2.17 | 각 저장 대상의 충돌·대조와 로컬 확정 상태를 분리한다. 전체 원격 파일의 원자적 쓰기/자동 복구를 가정하지 않는다. 영속 저장·예약·비밀 구현의 선정은 기존 설계 기준을 유지한다 | 강제 종료·대상별 충돌·재시작 시험, 미실행 |
| NFR3.6 | JSON·수치·시간대 도구와 보안/변경 검증의 실제 버전·입출력·결과를 증거에 연결하고 명세 문서 검토와 실제 실행을 따로 표시한다 | 구현 도구 및 GTA-NUMERIC-1·IANA 시간대 적격성 시험, 미실행 |

2026-12-27 기준 코드 조사에는 Rust/Cargo, serde/serde_json 및 `reqwest`를 이용하는 미커밋 Garmin 조회 경계가 보인다. 이는 CLI·예약·Drive·GitHub에 연결된 완성품이나 이 설계의 전체 검증이 아니다. 1.0 계약의 승인·정책·안전·Calendar·LLM 조건은 유지하며, 2.0 전체 스키마·registry·digest와 양 소비자 시험은 초안이다.

## 검증 계획과 증거

| 대상 | 입력·조건 | 기대 결과·근거 | 환경 | 현재 상태 |
|---|---|---|---|---|
| Garmin 명세 | 공식 Swagger의 지문과 필드/타입 변화 | 변경·영향 분류와 후속 회귀; [계약](../../../inception/contract-design/contract-summary.md) | 공개 명세 대조 | 2026-12-27 관측, 차기 변경 검증 미실행 |
| Garmin 합성 | 인증 거절·429·빈 페이지·중복·리비전 부재 | 오류/PARTIAL, 리비전 확인 불가 시 종료·기존 유효본 보존 | 합성 대역 | 이 NFR 단계 미실행 |
| Garmin 실조회 | 사용자 승인 개인 키, 러닝·수영 각 1건 | 토큰·목록·상세 상태와 필드 존재만 확인, 값·ID 비공개 | 사용자 승인 계정 | 2026-12-27 제한 관측; 실패·전체 페이지·변환·제품 통합 미검증 |
| Google Drive | 허용된 개인 계정, 합성 객체·권한 거절·쓰기 유실·충돌 | 대상별 확인/오류·UNKNOWN 대조, 기존 파일 보존 | 명시적 허용된 실제 계정 및 별도 합성 대역 | 미실행 |
| GitHub | 허용된 개인 비공개 저장소, 합성 객체·권한·충돌·쓰기 유실 | 다른 대상 성공 보존, 충돌·UNKNOWN 식별, 비밀 배제 | 명시적 허용된 실제 저장소 및 별도 합성 대역 | 미실행 |
| 로컬 성능·복구 | 기준 부하 10,000 활동·300 세션, 강제 종료 및 중첩 | 측정치·오류 기록, 2초/60초/1 GiB 목표 및 복구 기준 확인 | Ubuntu 기준 환경·합성 데이터 | 미실행 |

기능 검토에서 수용된 사용자/운동 시간대 경계 검색, 활동 ID의 전역 유일성과 반복 관측 충돌, 28개 Swagger 경로·112개 스키마 분류의 불완전성은 해결된 것으로 표시하지 않는다. 기존 문서 승인과 실제 제품 인수·서비스 적격성은 별개다.
