# 빌드·시험 요약

입력: [계획](../code-generation/code-generation-plan.md), [단위 시험 지침](../code-generation/unit-test-instructions.md), [코드 요약](../code-generation/code-summary.md). Python 합성 도구와 Rust 빌드는 성공했고 합성 시험 19개가 통과했다. 기존 Python 테스트는 고정 의존성을 갖춘 격리 환경에서 통과했고 Rust 전체 테스트는 제한 없는 환경에서 통과했다(실제 Garmin 시험 1개 제외). 요구사항 추적 미연결과 원격 제어 미검증 때문에 전체 결과는 **실패**다. 서비스 배포 적격성을 주장하지 않는다.

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| T-BUILD | build-instructions.md | Python 컴파일·Cargo 빌드 성공 | 둘 다 종료 0 | [시험 결과](test-results.md) | build-and-test | Met |
| T-UNIT | unit-test-instructions.md | 합성 단위·경계 시험 통과 | 19개 통과 | test-results.md | build-and-test | Met |
| T-REGRESSION | Testing Contract / security-patch | 기존 자동 테스트 통과 | 격리 의존성 Python 및 제한 없는 Rust 테스트 통과; Garmin 실조회 1개 제외 | test-results.md | build-and-test | Met |
| T-BUDGET | nfr-requirements/performance-requirements.md NFR4.1 | 입력 64 KiB·깊이 8·호출 12회 초과 호출 전 차단 | 합성 경계 시험 통과 | test-results.md R-06 | build-and-test | Met |
| T-TIME | nfr-requirements/performance-requirements.md NFR4.1–NFR4.2 | 전체 5분·호출 30초 제한 | 로컬 계산 시험 통과; 외부 연결 강제 미확인 | test-results.md | build-and-test | Unverified |
| T-RESPONSE | nfr-design/performance-design.md | 응답 65,536바이트 제한 또는 판정 불가 | 외부 도구의 수신 제한·완전 바이트 측정 미확인 | test-results.md | build-and-test | Unverified |
| T-STATE | nfr-requirements/reliability-requirements.md NFR4.5–NFR4.6 | 실패·미확인 결과를 성공으로 표시하지 않음 | 명시적 반환 판정의 합성 테스트 통과 | test-results.md R-04 | build-and-test | Met |
| T-CLEANUP | nfr-design/performance-design.md | 순차 호출에서 정리 예산 예약 | 합성 공유 예산 회귀 시험 통과 | test-results.md R-07 | build-and-test | Met |
| T-BYTES | nfr-requirements/reliability-requirements.md NFR3.1 | 로컬 완전 바이트의 길이·내용 비교 | 합성 일치·불일치·불완전 테스트 통과 | test-results.md | build-and-test | Met |
| T-TRACE | 코드 작성 traceability.json | 적용 요구사항을 근거에 연결 | 상위 15개 중 8개 미연결, 상세 GAP 16건; 누락됐던 세부 항목 5개 추가 | cross-unit-traceability.md | code-generation | Not Met |
| T-CI | Testing Contract | CI 실행 | 이 계획에는 CI Pipeline 없음 | 승인된 실행 계획 | N/A | N/A |

통합 경계는 모의 객체를 사용했다. Drive 업로드·읽기·개정 목록 조회는 별도의 직접 관측이며, 실제 제품의 정책·승인·게시 적격성을 증명하지 않는다. 사용자 직접 확인이 필요한 웹·모바일은 이번 이슈 완료 조건이 아니다. 합성 파일은 휴지통에 남을 수 있다.
