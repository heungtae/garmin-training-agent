# Contract Design 질문

## Q1. #11의 로컬 CLI를 외부 계약 경계로 명세할까요?

기존 승인 계약 C01은 U1에서 U2로 배포하는 고정 버전 교환 명세입니다. #11은 CLI로 설치·수동 백그라운드 시작·중지·기본 제거를 제공하지만, 승인 자료에는 명령 이름과 인자, 출력 및 종료 코드가 정해져 있지 않습니다.

A. 로컬 CLI를 사용자에게 공개되는 외부 계약으로 포함하고, 이번 단계에서 명령·인자·출력·오류/종료 코드까지 계약으로 고정한다.
B. 로컬 CLI는 사용자 인터페이스로 두고 외부 API 계약으로 명세하지 않는다. 이번 단계에서는 C01만 보존한다.

[Answer]: B

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct
