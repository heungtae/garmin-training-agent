# L01 호스트 구성

[기능 명세](../functional-design/functional-spec.md), [비기능 설계](../nfr-design/logical-components.md), [구성](../../../inception/domain-design/components.md), [계약 요약](../../../inception/contract-design/contract-summary.md)에 따른다.

## Deployment

| Facet | Choice | Rationale |
|---|---|---|
| 실행 | Ubuntu 24.04 이상 한 PC, 한국어 CLI, 일반 사용자 런타임 | 승인된 운영 및 관리 권한 경계 |
| 네트워크 | 로컬 설치 및 실행 경계 | 서비스 공개·외부 배포 없음 |
| 저장 | 설치 시 확인한 로컬 보호 경로 | 원 소유권과 기존 데이터 보존 |
| 환경 | 제공 환경에서 테스트 및 단일 대상 호스트 설치 | 지원 OS와 실제 관측 조건 기록 |
| 자원 구성 | 승인된 시스템 관리자 경계 | 확인된 등록만 변경하거나 중단 |
| 크기 | 승인 U2의 한 사용자·한 PC 기준 | 후속 부하 적격은 별도 확인 |

## Infrastructure Services

| Service | Role | Configuration | Notes |
|---|---|---|---|
| Ubuntu 시스템 관리자 | 등록 상태 관측 및 관리 | 승인된 서비스 및 타이머 대상, 확인된 권한 | 실행 중 작업·관련 없는 등록 보존 |
| 로컬 파일시스템 | 설치 및 보존 자료 경계 | 승인된 루트·소유자·권한 검사 | 추가 원격 저장·인프라 배포 없음 |
