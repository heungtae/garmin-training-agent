## Architecture Analysis

## 현재 기준 커밋 확인

이번 스캔에서 기준 커밋에 추적된 U2 Cargo 진입점이 없음을 확인했다. #11의 설치 파일 식별·제거 확인 표현은 참고 경계다. 실제 호스트와 systemd 상호작용은 이 검증에 포함되지 않는다. 아래 그림은 앞선 스캔의 계약 검증 흐름이다.

### 시스템 개요

정적 JSON Schema와 오프라인 Python 검증 테스트로 이루어진 저장소다. 교환 문서 형식과 테스트 소비자가 파일로 연결된다.

### 구성요소 관계

`spec/u1/registry.json`의 공통 자원을 `tests/u1/u1_validation.py`가 로컬 registry에 올린다. 구조 확인은 Draft 2020-12와 format checker를 사용한다. U2 소유 자원은 보존 검사에서만 별도 registry로 합성된다.

## Interaction Diagrams

```mermaid
sequenceDiagram
    participant F as 합성 벡터
    participant T as 계약 테스트
    participant R as 로컬 스키마 레지스트리
    F->>T: 사례와 기대 구조 판정
    T->>R: 계약 식별자로 검증기 조회
    R-->>T: 로컬 참조 기반 검증기
    T->>T: 구조 판정을 기대값과 대조
```

텍스트 흐름은 합성 벡터 선택, 로컬 계약 조회, 구조 검사 결과 대조 순이다. 데이터베이스, 외부 호출, 앱 진입점은 확인되지 않았다.
