## Architecture Analysis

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

## R-05 등록 입력 초점 분석

승인된 R-05 설계의 등록 흐름은 #12 보호된 영속 등록 의도와 #14 유효 확정 개정을 #15 OperationControl이 읽고, 설치 인스턴스 및 실제 systemd 단위 쌍을 대조해 근거를 확정하는 순서다. 확정 전 변경 또는 관측 실패 시 완료 근거를 공개하지 않는다. 이 흐름의 런타임 동작은 재검증 대기 중이다.
