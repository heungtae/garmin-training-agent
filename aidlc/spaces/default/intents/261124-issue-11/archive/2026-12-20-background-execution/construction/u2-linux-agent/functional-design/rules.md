# L01 업무 규칙

[승인 규칙 원문](../../../../261115-garmin-design/construction/u2-linux-agent/functional-design/rules.md)의 설치·등록·보존 관련 규칙을 발췌했다. 후속 기능에 관한 부분은 승인 범위를 참조하며 이 이슈는 L01 인수 기준을 구현한다.

```yaml
{
  "unit": "u2-linux-agent",
  "rules": [
    {
      "id": "BR1.1",
      "statement": "설치/초기화/제거는 데이터 삭제와 분리한다",
      "category": "policy",
      "applies_to": [
        "RuntimeConfiguration",
        "ScheduleRegistration",
        "MaintenanceRequest"
      ],
      "trigger": "CLI 설치·제거",
      "logic": "IF Ubuntu 24.04 이상 및 필요한 실행 권한/의존성이 확인되면 초기화 후보를 검증하고 예약 등록 상태를 확인한다. IF 지원 밖/권한 부족이면 원인·조치를 표시한다. IF 제거면 등록 실행을 중단하고 확인된 제거 범위만 처리하며 데이터 삭제는 별도 영향 확인을 요구한다.",
      "violation": "지원 밖/불충분 권한은 실패; 기존 유효 설정/자료 보존",
      "source": [
        "FR1.1"
      ]
    },
    {
      "id": "BR1.2",
      "statement": "설정 후보 전체 검증 후 유효본을 교체한다",
      "category": "validation",
      "applies_to": [
        "RuntimeConfiguration",
        "ServiceConnection",
        "SharingConsent",
        "RetentionPolicy"
      ],
      "trigger": "CLI 초기 설정·수정",
      "logic": "IF 최초 기간·수집 범위·선택 대상·독립 주기·IANA 시간대·인증 참조·보존 선택의 검증을 통과하고 기대 configurationRevision이 현재와 같으면 새 개정으로 확정한다. ELSE 필드별 오류/누락 및 수정 방법을 안내하고 기존 설정을 유지한다. 비밀 값은 조회 결과에 포함하지 않는다.",
      "violation": "무효/동시 변경은 설정 교체 금지; 미선택 보존 기간은 자동 삭제 금지",
      "source": [
        "FR1.2"
      ]
    },
    {
      "id": "BR1.3",
      "statement": "예약 등록 완료와 실제 로그아웃 실행 검증은 구별한다",
      "category": "policy",
      "applies_to": [
        "ScheduleRegistration",
        "ExecutionRecord"
      ],
      "trigger": "설정 확정 후 등록",
      "logic": "IF 유효 설정을 확정하면 두 jobPurpose를 별도 등록하고 실제 등록 상태를 관측한다. 로그인/로그아웃 각각의 실행 증거가 없으면 예약 지원 실측 완료를 표시하지 않는다. 종료/절전 중 실행은 보장하지 않고 복귀 시 누락을 재검사한다.",
      "violation": "등록 실패는 FAILED; 다음 예정 시각/실행 성공 추정 금지",
      "source": [
        "FR1.3"
      ]
    },
    {
      "id": "BR1.4",
      "statement": "수집/동기화와 계획 확인 주기는 독립 관리한다",
      "category": "constraint",
      "applies_to": [
        "RuntimeConfiguration",
        "ScheduleRegistration"
      ],
      "trigger": "주기 조회·변경·중단·재개",
      "logic": "IF 주기가 양수이며 유한 실행 프로필이 지원하면 해당 목적의 주기만 변경한다. 기본은 collectionInterval=PT1H, planCheckInterval=PT15M이다. IF PAUSED면 새 예약 실행을 시작하지 않으며 진행 중 외부 효과는 결과를 보존·대조한다. 재개는 유효 설정과 등록 결과를 확인한다.",
      "violation": "0/음수/지원 불가 주기 거절, 기존 값 유지",
      "source": [
        "FR1.4"
      ]
    },
    {
      "id": "BR3.7",
      "statement": "원격 사본 충돌·보존·삭제 영향은 명시 확인한다",
      "category": "policy",
      "applies_to": [
        "RepositoryConflict",
        "RetentionPolicy",
        "MaintenanceRequest"
      ],
      "trigger": "원격 변경·삭제·정리",
      "logic": "IF 원격 사용자 변경/삭제면 충돌을 기록해 자동 덮어쓰기/로컬 전파를 금지한다. IF 보존 기간 미설정이면 자동 삭제하지 않는다. IF 삭제 요청이면 로컬/원격/일정 범위와 복구 한계를 표시하고 같은 범위의 사용자 확인 후 소유자별 처리한다. 미해소 효과의 대조 근거는 삭제하지 않는다.",
      "violation": "무단 삭제/복구 보장 금지",
      "source": [
        "FR3.7"
      ]
    },
    {
      "id": "BR3.8",
      "statement": "비공개/허용 대상 확인 후 게시한다",
      "category": "authorization",
      "applies_to": [
        "ServiceConnection",
        "SharingConsent",
        "RepositoryPublication"
      ],
      "trigger": "각 신규 전송 직전",
      "logic": "IF 현재 목적·서비스·대상 권한/명시 동의·비공개 상태가 확인돼야 전송한다. 공개/허용 안 된 폴더/불명 권한은 보류한다. 실제 권한·현재성과 적격 프로필 문서의 존재를 구별한다.",
      "violation": "PERMISSION_DENIED/POLICY_UNVERIFIED/POLICY_STALE",
      "source": [
        "FR3.8"
      ]
    }
  ]
}
```

| 규칙 | 적용 |
|---|---|
| BR1.1 | 사전 확인과 설치/제거·삭제 분리 |
| BR1.2 | 유효 설정 보호 및 비밀 조회 제한 |
| BR1.3 | 목적별 등록 관측 |
| BR1.4 | 기대 개정 및 기존 상태 보존 |
| BR3.7 | 데이터 삭제의 별도 영향 확인 |
| BR3.8 | 소유자별 처리 결과와 잔존 범위 |
