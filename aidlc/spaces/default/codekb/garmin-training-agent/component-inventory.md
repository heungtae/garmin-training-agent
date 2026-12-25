# 구성 요소

## U1 계약 스키마

`spec/u1/`의 common 및 C01–C08과 기본 레지스트리가 공통 교환 구조를 정의한다. C03 Detail 프래그먼트를 등록한다.

## U2 보존 스키마

같은 폴더의 별도 레지스트리가 LLM_REQUEST, LLM_RESPONSE, EVALUATION을 보존한다. EVALUATION은 common을 참조한다.

## 계약 검증 도구

`tests/u1/`의 테스트와 지원 모듈이 스키마 인벤토리, 고정 해시, 로컬 참조, 합성 문서 유효성을 검사한다.

## 제품 요구사항

`docs/GARMIN_TRAINING_AGENT_REQUIREMENTS.md`가 제품 범위·수용 기준과 외부 검증 전제를 정의한다. R-05의 구현 의존성은 등록 #15, 제거 #11, 영속 의도 #12, 확정 설정 #14다.
