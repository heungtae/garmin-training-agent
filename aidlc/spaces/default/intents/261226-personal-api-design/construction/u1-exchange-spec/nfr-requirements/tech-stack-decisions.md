# U1 공통 교환 명세 — 기술 결정

기준은 [requirements](../../../inception/requirements-analysis/requirements.md), [contract-summary](../../../inception/contract-design/contract-summary.md), U1 [functional-spec](../functional-design/functional-spec.md)·[rules](../functional-design/rules.md), 현재 [technology-stack](../../../../../codekb/garmin-training-agent/technology-stack.md) 및 [security-requirements](security-requirements.md)이다. 기존 `261115-garmin-design`의 [기술 결정](../../../../261115-garmin-design/construction/u1-exchange-spec/nfr-requirements/tech-stack-decisions.md) U1-TD-001~006은 유지한다. 이 intent의 NFR 번호는 이전 intent의 같은 번호와 다르다.

| ID | 결정과 근거 | 결과·검증 경계 | 연결 |
|---|---|---|---|
| U1-PAPI-TD-01 | 버전별 UTF-8 JSON을 기계 판정 자료, Markdown을 사람용 설명으로 유지. Draft 2020-12 Schema와 고정 로컬 registry를 사용 | 허용되지 않은 원격 참조를 자동 수신하지 않는다. 문서가 실제 클라이언트의 생성·읽기·저장을 증명하지는 않는다. | NFR1.5, NFR2.1 |
| U1-PAPI-TD-02 | 기존 Common·C01~C08 1.0.0을 불변으로 유지하고 지표/동의 변화는 C03/C04 2.0.0 초안으로 분리 | 2.0은 전체 스키마·registry·digest·U2/U3 독립 부합 검증 전 draft다. U1 기능 설계의 최종 버전·배포 상태 전이 검토 지적이 미해결이다. | NFR2.1, NFR3.3 |
| U1-PAPI-TD-03 | 2.0에서 개인 활동 지표의 각 grant와 상태·단위를 명시하고 미허용 값은 고정 withheld로 표현 | 별도 동의 없이 공유 범위가 늘지 않는다. 실계정 자료의 제공 여부와 원천 단위는 공급자·활동별 관측으로 분리한다. | NFR1.2, NFR1.3, NFR2.2 |
| U1-PAPI-TD-04 | 코드나 클라이언트 언어가 아니라 명세와 합성 사례를 U1이 소유하고 실제 검증기·실행 환경은 소비자가 적격화 | Rust 도구/의존성의 현행 코드 기록을 U1 명세가 새 언어·프레임워크로 선정한 것으로 취급하지 않는다. 성능·규모 SLA는 spec에 부여하지 않는다. | NFR3.2, NFR3.3 |

## 대안과 트레이드오프

기존 1.0의 고정 슬롯에 신규 지표를 임의 삽입하거나 `extensions`로 숨기는 방식은 기존 소비자의 필수 필드·정책과 충돌하므로 채택하지 않는다. 별도 2.0은 소비자별 새 적합성 증거와 정책 승인이 필요하다. 사용자에 의해 제외된 1.0 수신자 전환 지적 R-06은 해결된 것으로 기록하지 않는다.

명세 검사에 공급자 SDK나 실계정 접근을 필수로 삼는 대안은 U1의 독립 검증 경계를 깨므로 사용하지 않는다. 대신 공식 Swagger와 현장 관측은 별도 근거로 연결하고, 합성 계약 검사와 실제 Garmin·Drive·GitHub·ChatGPT 결과를 구분한다. 최초 release의 JSON Schema 및 일반 JCS·십진·시간대 도구 적합성은 실제 실행 증거가 필요하며 라이브러리 이름만으로 확정하지 않는다.

유효한 `sourceRevision`의 원천 연결이 미검증이면 오류 표시 후 해당 실행을 종료하는 사용자의 결정을 유지한다. 이 문서는 임의 리비전 생성이나 Garmin의 지속적 변경 감지 보장을 새로 요구하지 않는다. 개인 비상업적 사용에 관한 Garmin의 실제 이용 약관은 별도 사업 계약의 유무와 무관하게 적용된다.
