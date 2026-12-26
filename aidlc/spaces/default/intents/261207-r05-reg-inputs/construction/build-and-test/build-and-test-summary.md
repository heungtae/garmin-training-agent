# 등록 입력 검증 요약

합성 검증, 기존 U1 회귀와 계약 보존 검사, 요구사항 추적을 완료했다. 검증 대상은 문서와 합성 입력이다. 수정된 추적 대상은 독립 재검토에서 확인됐으며, 그 뒤 계획·테스트 지침에 추가한 기록은 검토 횟수 제한으로 재검토되지 않았다.

[작성 계획](../code-generation/code-generation-plan.md), [단위 테스트 지침](../code-generation/unit-test-instructions.md), [작성 결과](../code-generation/code-summary.md)를 실행 근거로 사용했다.

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| V01–V09 | 승인 기능 설계 | 합성 판정과 누락 회귀 통과 | 사례 54개와 회귀 10개 통과 | [실행 결과](test-results.md) | Build and Test | Met |
| U1 회귀 | Testing Contract | 기존 테스트 통과 | 교환 43, 구조 18, 계약 보존 5 통과 | [실행 결과](test-results.md) | Build and Test | Met |
| FR1–FR4, NFR1–NFR2 | 승인 요구사항 및 Testing Contract | 식별자 일치, 합성 자료만 사용, 공유 경로 보존 | 6개 ID 추적, 공유 경로 변경 0 | [최종 추적](cross-unit-traceability.md) | Build and Test | Met |

실제 #12 저장 보호, #14 개정 연결, #15 발행 확정, #11 제거 및 Ubuntu 관리자 환경 적격성은 포트폴리오 통합의 미검증 조건이다.
