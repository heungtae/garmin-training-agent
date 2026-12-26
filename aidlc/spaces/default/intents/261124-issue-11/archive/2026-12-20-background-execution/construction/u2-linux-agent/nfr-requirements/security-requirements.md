# 보안 요구사항

[기능 명세](../functional-design/functional-spec.md), [규칙](../functional-design/rules.md), [엔티티](../functional-design/entities.md), [요구사항](../../../inception/requirements-analysis/requirements.md), [계약](../../../inception/contract-design/contract-summary.md)에 따른다.

- NFR1.1 · 설치·초기화·실행·제거와 오류·재시도·진단에서 합성 비밀 표식의 출력과 생성물 노출을 0건으로 유지한다.
- NFR1.2 · 승인된 로컬 경계를 적용한다. 허용 경로 이탈과 심볼릭 링크를 통한 범위 변경을 포함해 승인하지 않은 쓰기와 삭제가 0건이어야 한다.
- NFR5.1 · 병합된 U1 스키마와 규범을 보존한다. 구조 검사와 전체 JSON JCS·SHA-256 다이제스트 대조는 각자의 증거로 확인한다.
