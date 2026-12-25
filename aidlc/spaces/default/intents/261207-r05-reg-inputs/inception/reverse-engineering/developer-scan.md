## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**
  - `docs/`에서 설치·설정·예약·재설치 요구사항과 수용 기준을 확인했다.
- **Skimmed only**
  - 저장소 나머지는 이전 CodeKB 기록을 참고했다. 승인된 R-05 기능 설계의 기능 명세, 엔티티, 규칙은 읽기 전용 설계 근거로 대조했고 현재 워크트리 소스의 검증 범위에는 포함하지 않았다.
- **Left out**
  - 생성된 산출물, 설치 의존성, 도구 캐시는 열지 않았다.

### Packages Found

- `docs/` · 제품 요구사항 및 결정 기록 안내. 새 빌드 패키지는 이번 확인 범위에 없다.

### Build System

- **Type** · INS-001의 Linux/Rust 요구사항을 확인했다.
- **Config Files** · 문서 범위에서 대상 빌드 설정을 확인하지 않았다.
- **Build Dependencies** · #11 기반과 #12·#14 연결 구현은 통합 조정 대상이다.

### APIs Discovered

- 제품 요구사항의 CLI 운영 경계는 INS-008에서 확인했다. #12와 #14의 소비자는 승인 설계의 #15 OperationControl이다. 공개 API 변경은 승인 설계에 없다.

### Frameworks & Libraries

- 승인 설계는 systemd timer 및 oneshot의 실제 적용 상태 관측을 사용한다. 버전과 설정은 검증 범위에 없다.

### Test Coverage

- **Test Directories** · 기존 CodeKB에 기록된 구현·테스트 범위는 재검증하지 않았다.
- **Test Frameworks** · 확인하지 않았다.
- **Coverage Config** · 확인하지 않았다.
- 문서의 AT-001과 승인 설계 S01·S02·S05를 대조했다. 테스트는 실행하지 않았다.

### Code Quality Indicators

- **Linting / CI/CD** · 이번 정적 문서 분석에서 확인하지 않았다.
- **Documentation** · INS-002~004는 설정과 자동 등록, 이후 주기 변경을 다루고 INS-010은 재설치·업데이트 이후 설정 보존을 요구한다.

### Technical Debt Signals

- #14의 `configurationId`와 `configurationRevision`은 실효 확정 개정에 연결해야 한다. 누락·미확정·불일치·발행 시점 변경은 보류 사유다.
- #12의 보호된 영속 의도는 현재 등록 시도에 연결되어야 한다. 누락·관측 불가·등록 시도 불일치 시 근거 발행을 보류한다.
- #15가 두 입력과 설치 인스턴스, 목적, 실제 단위 쌍을 발행 확정 시점까지 일치시킬 구현 근거는 후속 통합의 확인 사항이다.

## Handoff Summary

- **Intent-relevant finding** · 제품 요구사항 89–97행 및 AT-001은 스케줄 등록·변경과 구성 보존을 요구한다. 승인 R-05 기능 명세의 등록 근거 발행 1–3 및 BR1.1은 #12 보호 의도와 #14 확정 개정의 역할과 일관성 경계를 명시한다.
- **Risks / follow-up** · 승인 설계의 S01·S02·S05는 합성 검증 기대값이다. 실제 #15 발행, #11 제거와 Ubuntu 관리자 환경은 검증되지 않았다. 공유 형식·파일 경계는 통합 조정이 필요하다.
