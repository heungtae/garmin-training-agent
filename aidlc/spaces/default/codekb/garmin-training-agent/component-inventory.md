# 컴포넌트 인벤토리

## U1 교환 스키마

`spec/u1/`의 공통 정의 및 C01–C08. C02는 C01을, 각 교환 계약은 해당 공통 타입을 로컬 URN으로 참조한다.

## U2 소유 보존 스키마

`spec/u1/`에 함께 보존된 LLM_REQUEST, LLM_RESPONSE, EVALUATION. 별도 manifest로 등록해 기존 승인 구조를 검증한다.

## 로컬 계약 레지스트리

`spec/u1/registry.json` 및 `u2-owned-registry.json`. 레지스트리 의존성은 검증 도우미에서 명시적으로 설정한다.

## U1 검증 하네스

`tests/u1/`의 unittest, 승인 지문, 로컬 검증기 생성 코드와 합성 벡터. 런타임 어댑터 및 원격 데이터 의존성이 없다.

## 제품 요구사항과 운영 지침

`docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`, README 및 프로젝트 작업 규칙에서 제품 목표, 외부 검증 전제와 개발 환경을 설명한다.

U2 승인 설계의 소유 컴포넌트는 [아키텍처](architecture.md)에 열거했다. 해당 컴포넌트는 기준 커밋에서 실행 코드로 아직 제공되지 않는다.
