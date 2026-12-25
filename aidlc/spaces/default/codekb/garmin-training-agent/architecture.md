## Architecture Analysis

### System Overview

현재 확인한 실행 구조는 로컬 계약 검증 도구다. 제품 실행 관점의 설치, 스케줄러, 저장소는 통합 요구사항에 기술되어 있다.

### Architectural Style

버전이 고정된 선언적 JSON Schema와 파일 기반 레지스트리로 검증을 구성한다.

### Component Relationships

```mermaid
flowchart LR
  vectors["합성 사례"] --> tests["계약 검증"]
  schemas["로컬 레지스트리 및 스키마"] --> tests
```

합성 사례와 로컬 레지스트리가 계약 검증에 입력된다.

### Data Flow

`case_vectors.py`가 기준 문서와 변경을 합성한다. `u1_validation.py`가 등록된 ID를 해석하고 Draft 2020-12 검사기를 제공한다. 테스트는 예상 판정과 결과를 비교한다.

### Key Design Decisions

정확한 인벤토리와 URN을 고정하고 외부 참조 해석을 허용하지 않는다. U2 형식 보존 항목은 기본 U1 레지스트리와 독립된 목록에 있다.

### Improvement Opportunities

R-05 후속 설계의 핵심은 OperationControl과 제거 경로가 함께 판별할 수 있는 등록 근거 및 관측 실패 처리다. 현재 C08의 작업 영수증은 해당 결합의 필수 요소를 규정하지 않는다.

## Interaction Diagrams

```mermaid
sequenceDiagram
  participant T as 계약 테스트
  participant V as 합성 사례 구성
  participant R as 로컬 검증기
  T->>V: 기준 문서와 사례로 검증 입력 구성
  V-->>T: 합성 문서
  T->>R: 계약 ID와 문서 검증
  R-->>T: 유효 여부
```

계약 테스트가 합성 문서를 구성하고 등록된 스키마로 검증하여 기대 결과와 대조한다.
