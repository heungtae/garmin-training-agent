# U2 보안·개인정보 요구사항 — Personal API 개정

## Sources

[functional-spec](../functional-design/functional-spec.md), [rules](../functional-design/rules.md), [requirements](../../../inception/requirements-analysis/requirements.md), [contract-summary](../../../inception/contract-design/contract-summary.md), [technology-stack](../../../../../codekb/garmin-training-agent/technology-stack.md), [기존 보안 요구사항](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-requirements/security-requirements.md). 이 문서의 NFR1~3과 상세 ID는 `261226-personal-api-design` 소속이며 기존 intent의 동명 ID를 덮어쓰지 않는다.

## 보호 경계와 위협

개인 Garmin 키·bearer 토큰, 활동/건강 원문·직접 식별자는 고위험 자료다. 개인 Drive·GitHub라 해도 목적·경로·최종 독자별 권한과 동의가 필요하다. 로그·예외·테스트 결과·공개 기록에 비밀이나 실제 활동 ID/값을 넣지 않는다. 사용자 비상업적 개인 사용은 별도 사업 계약을 가정하지 않지만 Garmin의 현재 이용 약관은 적용된다.

| 상세 요구사항 | 판정 기준 | 검증 조건·환경·상태 |
|---|---|---|
| NFR1.1 | 합성 키·토큰을 입력과 모든 실패 경로에 주입해 저장소·로그·진단·공개 산출물에 값이 노출된 건수 0 | 격리된 합성 실행·출력 검색, 미실행 |
| NFR1.2 | 키는 보호된 참조로 접근하고 토큰은 필요한 시간만 보유하며 허용되지 않은 redirect/로그에 전송하지 않는다 | 합성 인증·리다이렉트·거절·철회 시험; 수단 적격성 미실행 |
| NFR1.3 | Drive/GitHub/LLM 및 최종 독자 각각의 목적·필드·현재 동의를 확인한다. 철회·불명 시 신규 전송 0건; 2.0 지표는 같은 버전의 유효한 grant 필요 | 합성 grant 부재·철회·불일치·검증 불가 시험; 실제 계정별 권한 미검증 |
| NFR1.4 | GPS/FIT·수면/HRV 등 기존 기본 제외를 보존하고 비허용 값은 허용되지 않은 파생·설명·확장에 드러나지 않는다 | 합성 민감 자료와 0/부재/withheld 대비; 미실행 |
| NFR1.5 | 정확한 사용자·계획 버전·행위의 승인 근거, 안전 검증, 철회·현재성을 독립 확인하지 못하면 게시·변경·취소 자동화 0건 | 합성 위조 승인·불신 입력·철회 시험; 실제 승인 신뢰 경로 미검증 |
| NFR3.2 | 보안 검증 기록은 대상·근거·수행 시각·환경·결과·미실행 사유를 갖고 비밀과 활동 값을 제외한다 | 합성 결과·문서 검토, 미실행 |

## 인증 및 경계 처리

Garmin 개인 키로 토큰을 발급하고 Bearer로 조회한다. 거부·만료·철회는 성공이나 빈 자료가 아니다. 토큰은 최대 24시간 또는 키 만료 중 빠른 시점이며 refresh token은 제공되지 않는다. 원천 리비전을 C03에 안전하게 연결할 수 없으면 오류를 표시하고 해당 실행과 신규 게시를 중단한다. C03/C04 2.0은 명세·소비자 검증 전 초안이다.

2026-12-27 사용자 승인 계정의 러닝·수영 각 1건에 대한 제한적 조회가 관찰되었다. 이는 키 관리·권한 철회·Drive/GitHub 실제 접근 및 전체 데이터 경로의 보안 적격성 시험이 아니다. 기존 안전 검증과 공유 동의 미해소 조건은 유지한다.
