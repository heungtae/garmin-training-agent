# 빌드 및 테스트 요약

수정 후 빌드, 수집 합성 테스트 15개와 샌드박스 밖 전체 Rust 테스트가 통과했다. 샌드박스 안에서는 이전 전체 실행에서 기존 CLI 11개가 실패했다. 이는 해당 실행 환경 차이를 보여주며 지원 Ubuntu 전체 적격성의 증거는 아니다.

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| TEST-01 | code-generation-plan.md Testing Contract | 요구사항별 시험 및 수집 정상 경로 | 합성 수집 15개 통과, FR3·FR4·NFR3 증거 미완료 | test-results.md; cross-unit-traceability.md | build-and-test | Unverified |
| TEST-02 | code-generation-plan.md Testing Contract | 기존 테스트 통과 | 샌드박스 밖 전체 명령 종료 0; 실연동 시험 1개는 기본 실행에서 제외 | test-results.md | build-and-test | Met |
| FR3-COMPLETE | requirements.md FR3 | 종료 조건 미확인 시 불완전 명시 | 빈 페이지에 EndUnverified를 반환하나 원천 종료·정렬 보장은 미확인 | code-generation/reviews/review-02.md; cross-unit-traceability.md | build-and-test | Unverified |
| FR4-EVIDENCE | requirements.md FR4 | 공식 계약과 실제 근거 분류 | 페이지 종료, 수정·삭제, 실제 제한·실패 등 미확인 | code-generation/garmin-api-evidence.md | build-and-test | Unverified |
| NFR3-EVIDENCE | requirements.md NFR3 | 요구사항별 시험과 실환경 결과 구분 | 합성 12개 및 실제 최소 조회 성공, 관련 계약·경계 근거 부족 | test-results.md | build-and-test | Unverified |

## 준비 상태

빌드 가능. 수집 단위 시험과 전체 기본 Rust 테스트는 통과했으나 미검증 기준이 있어 전체 검증 완료 또는 #2 종료 가능 상태가 아니다. 문자열 ID 보존을 보완했으며 정확한 `.`·`..`는 URL 정규화 위험으로 거절한다. Garmin의 해당 ID 허용 여부는 미검증이다. 합성 테스트와 실제 계정의 최소 정상 조회는 분리한다.
