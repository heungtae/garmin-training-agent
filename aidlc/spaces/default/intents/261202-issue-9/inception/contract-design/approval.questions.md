# Contract Design 검토

승인된 U1 단위·의존성, U1 기능 설계 및 #8 교환 계약을 대조해 C01~C08과 S02 검증 경계를 정리했습니다. FR8.7의 활성 경로 누락 합성 사례를 포함했습니다. #8 계약 보존 검사와 기준 커밋 대비 `spec/u1`, `tests/u1` 차이 검사가 통과했습니다.

독립 검토는 `READY`로 판정했고 다음 두 사항을 남겼습니다.

- R-01 (Major) C04 grant에서 분석용 9개 항목만 추려 ASCII 정렬한 집합을 대조하고, 분석 이외의 키가 포함된 정상 사례를 추가합니다.
- R-02 (Minor) C05의 구조를 통과한 의미 위반에도 계획 전체를 보류하고, C06을 전체 C05 digest, 현재 C04 정책 digest 및 정확한 행위에 결합하는 WF5 기준을 명시합니다.

Approve는 열린 두 발견 사항을 위험으로 수용하고 Functional Design으로 진행합니다. Request Changes는 두 사항을 현재 계약 대조 문서에서 보완하도록 요청합니다.

1. **Approve**
2. **Request Changes**

[Answer]:
