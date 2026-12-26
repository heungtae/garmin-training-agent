## Architecture Analysis

### System Overview

기준 커밋의 제품 산출물은 로컬 스키마·합성 벡터와 Python 검증 하네스다. 승인 U2 설계의 설치형 실행 아키텍처는 구현 대상이다.

### Architectural Style

공유 명세를 U2·U3가 각각 소비하는 계약 중심 구조다. `fixed_registry()`의 기본 해석 범위는 U1 manifest의 로컬 리소스로 제한된다. U2 소유 LLM 스키마를 검증하는 확장 registry는 별도로 구성한다.

### Component Relationships

```mermaid
flowchart LR
    V["합성 테스트 벡터"] --> T["U1 검증 하네스"]
    M["로컬 계약 레지스트리"] --> T
    S["U1 교환 스키마"] --> M
    O["U2 소유 스키마"] --> E["보존 검증용 확장 레지스트리"]
    M --> E
    E --> T
```

텍스트 흐름은 두 로컬 레지스트리와 합성 벡터를 U1 검증 하네스에 넣어 계약 구조와 보존 여부를 확인하는 방식이다.

### Data Flow

벡터 로더가 합성 fixture 사본에 사례별 작업을 적용하고, 검증기가 등록 URN을 해석해 Draft 2020-12 구조 및 format 결과를 예상값과 비교한다.

### Key Design Decisions

U2 승인 설계의 일곱 경계는 OperationControl, DataAccessPolicy, ActivityCollection, AnalysisPublication, PlanAdmission, PlanEvaluation, CalendarDelivery다. 컴포넌트는 식별자·불변 버전으로 참조를 전달한다. Drive 교환과 동기 논리 호출의 경계는 승인 설계에 따른다.

### Improvement Opportunities

#11의 설치 및 제거 경로는 U1 계약 검증과 별개의 증거를 남겨야 한다. 기존 예약과 데이터 보존을 Ubuntu 지원 및 권한 확인과 함께 실환경에서 검증할 필요가 있다.

## Interaction Diagrams

```mermaid
sequenceDiagram
    participant Case as 합성 사례
    participant Test as U1 테스트
    participant Registry as 로컬 레지스트리
    Case->>Test: 합성 문서와 계약 식별자
    Test->>Registry: 버전 고정 로컬 참조 해석
    Registry-->>Test: 등록 스키마
    Test->>Test: 구조 검사 결과와 예상 판정 비교
```

텍스트 흐름은 합성 사례 입력, 로컬 참조 해석, 구조검사, 예상값 대조 순이다. 실제 운동 데이터 처리 거래는 승인 설계에만 있다.
