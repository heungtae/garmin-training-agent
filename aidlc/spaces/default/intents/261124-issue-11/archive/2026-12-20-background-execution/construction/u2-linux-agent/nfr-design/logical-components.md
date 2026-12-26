# L01 논리 구성과 적용 범위

[기능 명세](../functional-design/functional-spec.md)의 설치 수명주기와 [기술 기준](../nfr-requirements/tech-stack-decisions.md)을 적용한다.

[U2-L01 원문](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/logical-components.md#u2-l01)과 [구성표](../../../inception/domain-design/components.md)의 일곱 원 소유 경계를 따른다. OperationControl은 설치·초기화·실행·제거의 CLI와 승인된 OS 관리 경계를 조정한다. 다른 여섯 모듈은 기존 책임과 어댑터 경계를 유지하며, 후속 실제 업무 호출을 L01에 포함하지 않는다. 공유 저장 자원이 원 소유자의 쓰기 권한을 바꾸지 않는다.

설치와 런타임의 실패 도메인을 분리한다. 기존 실행·등록의 영향은 확인된 관리 대상 범위에 한정한다. 실제 관리 상태를 읽지 못하면 결과를 미확인으로 남긴다. [U2 후보 기준](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/nfr-design-questions.md)의 도구 체인과 사용 의존성만 호환성을 확인한 뒤 고정한다.
