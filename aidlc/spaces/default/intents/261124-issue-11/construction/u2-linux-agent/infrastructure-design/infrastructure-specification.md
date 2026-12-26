# L01 실행 환경 명세

[성능 설계](../nfr-design/performance-design.md), [보안 설계](../nfr-design/security-design.md), [규모 설계](../nfr-design/scalability-design.md), [복구 설계](../nfr-design/reliability-design.md), [관측 설계](../nfr-design/observability-design.md), [논리 구성요소](../nfr-design/logical-components.md), [기능 명세](../functional-design/functional-spec.md), [도메인 구성](../../../inception/domain-design/components.md) 및 [C01 계약](../../../inception/contract-design/contract-summary.md)을 따른다.

## Deployment

| Facet | Choice | Rationale |
|---|---|---|
| Compute model | Ubuntu 24.04 이상 호스트에서 사용자가 CLI로 시작하는 일반 사용자 백그라운드 프로세스 | 수동 시작 요구를 구현한다. 서비스 관리자에 등록하지 않는다. |
| Networking topology | 없음 | L01에 수신 서비스나 외부 네트워크 경계가 없다. |
| Storage strategy | 설치별 검증 경로의 로컬 상태와 기존 사용자 자료 | 상태와 자료 보존 경계를 적용한다. |
| Environments | 개발 합성 검증 및 지원 Ubuntu에서의 실제 검증 | 둘의 결과를 구분하며 미실행 OS는 미검증으로 남긴다. |
| IaC approach | 호스트 인프라 코드/프로비저닝 없음 | 제품 변경은 로컬 프로그램이다. |
| Resource sizing | 별도 서버/컨테이너 용량 없음 | 단일 PC 범위이며 처리량 목표는 후속 범위다. |

## Infrastructure Services

| Service | Role | Configuration | Notes |
|---|---|---|---|
| 없음 | N/A | 데이터베이스, 캐시, 큐, 검색, CDN, DNS 또는 로드밸런서를 추가하지 않음 | 외부 인프라 서비스 없음 |
| 로컬 파일시스템 | 로컬 상태 및 사용자 자료 | 검증된 설치 루트, 사용자 소유권·권한, 원자 상태 저장 | 기본 제거는 사용자 자료를 보존 |

## Shared Infrastructure

여러 Unit이 공유하는 배포·운영 리소스가 없다. 프로세스·설정·자료 범위는 U2 내부 설치별로 분리한다.

## 범위 제외

systemd service/timer 등록, systemd 상태 검사, 부팅·로그아웃·절전 복귀 자동 시작, 호스트 설정 변경은 L01에서 하지 않는다. 목적별 예약, 로그아웃, 부팅, 절전 복귀 요구는 후속 요구로 유지한다.
