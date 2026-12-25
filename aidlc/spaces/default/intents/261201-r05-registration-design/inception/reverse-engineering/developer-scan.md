## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**: `./`의 제품 소스 범위. 요구사항 및 저장소 안내, `spec/u1/`의 스키마·레지스트리, `tests/u1/`의 검증 코드·합성 벡터를 조사했다.
- **Skimmed only**: 없음.
- **Left out**: 설치된 AI-DLC와 워크플로 기록, 로컬·생성 파일, Git 메타데이터.

### Packages Found

- `spec/u1/`의 U1 계약 스키마·레지스트리 및 이전된 U2 내부 스키마 참조본.
- `tests/u1/`의 Python 계약 검증 도구와 합성 사례.
- `docs/`의 제품 요구사항과 ADR 작성 안내.

### Build System

- 제품 빌드 매니페스트가 없다. 제품 요구사항의 DEC-001·002는 Rust와 Linux를 정한다.
- `tests/u1/requirements.txt`는 `jsonschema[format]==4.19.2`를 선언하며 검증기는 `referencing`의 로컬 레지스트리를 사용한다.

### APIs Discovered

- 내장 애플리케이션 엔드포인트와 CLI 구현은 현재 소스에 없다.
- U1 레지스트리는 common 및 C01–C08과 C03 Detail 프래그먼트를 고정한다. 별도 레지스트리는 U2 소유 LLM 요청·응답·평가 형식을 보존한다.

### Frameworks & Libraries

- JSON Schema Draft 2020-12, Python 표준 라이브러리 `unittest`, `jsonschema`와 `referencing`.

### Test Coverage

- `tests/u1/`에 54개 구조 사례가 있으며 U1 43개, 보존된 U2 형식 11개로 나뉜다. 원시 입력 7개 및 의미 검증 23개는 벡터의 별도 그룹이다.
- 커버리지 설정과 예약 등록·제거 검증은 찾을 수 없다.

### Code Quality Indicators

- 승인 스키마와 원본 벡터의 해시, 제한된 참조 해석, 스키마 및 형식 제약을 검사하도록 구성되어 있다.
- 제품 CI 및 린트 매니페스트가 없다. README의 초기 상태 설명은 추가된 검증 코드와 문서의 기술 결정을 반영하지 않는다.

### Technical Debt Signals

- 예약 소유권 판단에 사용할 설치 인스턴스, 확정 설정 개정, 보호된 등록 의도, 실제 systemd 단위 사이의 결합 및 관측 경로가 없다.

## Handoff Summary

- **Intent-relevant finding**: 요구사항 §4.1 INS-001–005·008·010과 §7 AT-001이 설치·예약·보존을 규정한다. 현재 저장소의 계약과 검증 도구에서는 OperationControl의 등록 발행 증거를 찾을 수 없다. C08은 작업 영수증이며, 해당 스키마에 설치 인스턴스·설정 개정·단위 내용 증명 필드가 정의되어 있지 않다.
- **Risks / follow-up**: 등록 생산자 #15와 제거 소비자 #11, 보호 의도 #12 및 확정 개정 #14는 배정에서 제공된 의존성이다. 포트폴리오에서 공유 형식은 제공되지 않았다. 발행 경로 증거와 Ubuntu 관리자 검증이 필요하다.
