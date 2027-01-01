# 아키텍처

## System Overview

단일 Cargo workspace의 Rust CLI/라이브러리와 별도 Python U1 검증 모듈로 구성된 저장소다. 계획된 외부 저장 및 일정 전달 모듈은 아직 구현되지 않았다. Garmin 수집은 공개 라이브러리 함수로 존재하며 CLI에서 호출하지 않는다.

## Architectural Style

설치형 로컬 CLI와 라이브러리의 단일 저장소다. Python 검증기는 별도 함수 집합으로 배치되며 런타임 연결이 코드상 확인되지 않았다.

## Component Relationships

```mermaid
flowchart LR
  CLI[로컬 CLI] --> Contract[C01 계약 소비]
  CLI --> Control[운영 및 프로세스 제어]
  Collection[Garmin 수집 경계] --> Garmin[Personal API]
  U1[U1 Python 검증] --> Schemas[고정 JSON Schema]
  Publication[저장소 게시 경계] -. 미구현 .-> Storage[Drive 및 GitHub]
```

텍스트 대안: CLI는 로컬 계약과 운영 제어를 이용한다. Garmin 조회 경계와 U1 검증은 존재하지만 전체 수집·게시 경로로 결합되지 않았다.

## Data Flow

수집 함수는 호출자가 공급한 키로 토큰을 얻어 활동 목록·상세를 읽고 메모리 결과와 불완전 사유를 반환한다. 영속 저장이나 정규화·공유는 해당 함수에 없다. U1 검증은 별도로 제공된 바이트와 증거를 검사한다.

## Key Design Decisions

- 수집 전송은 고정 HTTPS 출처, 민감 header, 유한 크기·시간·페이지 예산을 사용한다.
- 운영 CLI는 C01 계약을 확인한 후 독립 worker를 시작한다. 등록 관측 입력의 운영 경계가 없으면 Hold한다.
- Python 투영은 현행 동의, 정책 digest, 읽기·저장 경로와 허용 필드를 대조하고 자유 서술에 대한 별도 분류 근거가 없으면 거부한다 (`src/u1_exchange/projection.py`). 계획 선언도 승인 프로필 미자격 상태를 반환한다 (`plans.py`).

## Improvement Opportunities

Personal API의 버전 변경과 개인 데이터 경계를 설계에서 추적하고 수집을 저장·정규화 및 사용자 흐름에 연결할 필요가 있다. 실제 처리·전송 권한과 데이터 완전성은 별도 검증 대상이다.

## Interaction Diagrams

```mermaid
sequenceDiagram
  participant Caller as 호출자
  participant C as 수집 경계
  participant G as Garmin Personal API
  Caller->>C: 키와 제한된 조회 요청
  C->>G: 토큰 발급 요청
  C->>G: 목록 및 상세 조회
  C-->>Caller: 메모리 결과와 불완전 사유
```

텍스트 대안: 호출자는 수집 함수를 직접 호출하고, 함수는 Garmin 토큰·목록·상세를 읽어 결과와 한계 상태를 돌려준다.
