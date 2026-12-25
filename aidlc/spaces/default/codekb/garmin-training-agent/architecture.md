## Architecture Analysis

### 시스템 개요

정적 JSON Schema, 오프라인 Python 교환 검증 모듈 및 합성 검증 테스트가 있다. 교환 문서 형식과 테스트 소비자가 파일로 연결된다.

### 구성요소 관계

`spec/u1/registry.json`의 공통 자원을 `tests/u1/u1_validation.py`가 로컬 registry에 올린다. 구조 확인은 Draft 2020-12와 format checker를 사용한다. U2 소유 자원은 보존 검사에서 별도 registry로 합성된다. 교환 모듈의 `documents.py`도 고정 U1 스키마를 사용하며 의미 검사는 별도 모듈에서 수행한다.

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

### U1 교환 문서의 로컬 데이터 흐름

```mermaid
flowchart LR
    Bytes["교환 JSON 바이트"] --> Document["고정 스키마 검사 및 JCS 해시"]
    Registry["로컬 U1 등록부"] --> Document
    Document --> Semantic["분석·동의·계획·결과 의미 검사"]
    Evidence["소비자가 제공한 근거"] --> Semantic
```

교환 JSON 바이트는 등록부에 고정된 구조 검사와 JCS 해시 산출을 거친다. 의미 검사 호출은 검증된 문서와 각 호출에 주어진 근거를 함께 확인한다.

### R-05 설계 연결점

`fe461ab`의 설치 식별 기반과 `21ef58b`의 #12·#14 입력 계약은 각각 별도 참조다. 후속 구현은 동일 시도의 설치와 입력을 대조하고 재시도에서 다시 읽어야 한다. 제품 경로의 실제 적용 및 발행은 이번 소스 조사에서 확인하지 않았다.
