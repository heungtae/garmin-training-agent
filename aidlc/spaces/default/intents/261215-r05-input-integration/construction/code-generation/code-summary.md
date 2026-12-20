# R-05 입력 통합 구현 결과

## 변경 범위

- `fe461ab`의 Cargo 작업 공간과 U2 설치 식별·확인된 제거 요청 기반을 가져왔다.
- `registration_inputs.rs`에 대상, 시도 경계, 입력 판정을 추가했다. 운영 경계는 현재 제공되지 않아 진입점은 보류한다.
- `21ef58b`의 원본 합성 사례와 Python 검증을 가져왔다.

## 검증

- 기존 U1 기준선 43개·18개·5개 통과. 원본 R-05 Python 테스트 3개 통과.
- 변경 후 U1 회귀 43개·18개·5개, U2 라이브러리 19개와 운영 경계 부재 통합 테스트 1개가 통과했다. Cargo 포맷 검사와 Clippy도 통과했다.
- V01의 두 목적과 V02·V03·V08의 누락 및 결속, V05의 시도 중 값 변경·원복과 V06의 세 출처별 이전 관측을 Rust 합성 테스트에 연결했다.
- V07의 원본 Python 테스트에서 합성 데이터 검사를 실행했다. V04·V09와 V05·V06의 실제 단위 및 발행 경계는 #15 후속 검증이다.

## 미완료

실제 운영 제공자는 연결되지 않았다. 합성 일관성 검증은 읽기 중 각 입력을 변경하고 원복하며 세대를 증가시키는 단일 스레드 모델이다. 실제 저장소의 동시 실행과 변경 보호는 검증하지 않았다. 원본 사례별 세부 테스트 연결은 검토 대상이다.

## 원본 54개 합성 사례 대조

기대·실제는 독립 Python 발행 모델의 이번 실행 결과다. Rust 열은 관련 입력 판정 테스트를 나타내며 #15 보류 항목은 실제 발행이나 Rust 입력 판정의 실행 결과가 아니다.

| 그룹 | 원본 사례 | 기대 | Python 실제 | Rust 대응 또는 후속 |
|---|---|---|---|---|
| V01 | collection sync | eligible | eligible | both_purposes_match_and_retry_rereads |
| V01 | plan check | eligible | eligible | both_purposes_match_and_retry_rereads |
| V02 | missing intent | hold | hold | missing_and_stale_inputs_hold |
| V02 | intent unreadable | hold | hold | missing_and_stale_inputs_hold |
| V02 | intent protection unknown | hold | hold | missing_authority_and_inconsistency_hold |
| V02 | wrong intent installation | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V02 | wrong intent configurationId | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V02 | wrong intent configurationRevision | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V02 | wrong intent scheduleId | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V02 | wrong intent jobPurpose | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V03 | missing revision | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V03 | uncommitted revision | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V03 | revision for another configuration | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V03 | different committed revision | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V03 | revision unobservable | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V04 | unexpected unit manager | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit manager | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unexpected unit target | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit target | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unexpected unit timerBody | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit timerBody | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unexpected unit oneshotBody | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit oneshotBody | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unexpected unit timerOverride | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit timerOverride | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unexpected unit oneshotOverride | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit oneshotOverride | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unexpected unit registered | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit registered | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unexpected unit active | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | unobservable unit active | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | expected body unobservable | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V04 | units unreadable | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | installation changes before commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | installation unobservable at commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | revision changes before commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | revision unobservable at commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | intent changes before commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | intent unobservable at commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | units changes before commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | units unobservable at commit | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V05 | commit consistency not proven | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V06 | interrupted attempt | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V06 | retry rereads four sources and holds for changed revision | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V06 | retry uses stale installation | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V06 | retry uses stale intent | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V06 | retry uses stale revision | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V06 | retry uses stale units | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V07 | report documents synthetic identity and deferred integration | eligible | eligible | Python test_evidence_coverage_and_boundary, #15 후속 |
| V08 | missing installation | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V08 | wrong installation | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V08 | installation unobservable | hold | hold | 독립 재현 표: original_input_cases_replay_each_observation_independently |
| V09 | missing timer | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |
| V09 | missing oneshot | hold | hold | #15 후속, Rust 입력 판정 범위 밖 |

## R-02 입력 출처별 독립 재현 증거

새 Rust 회귀 `registration_inputs::tests::original_input_cases_replay_each_observation_independently`는 원본 fixture의 적용 가능한 19개 행을 이름·변경 필드별로 실행한다. 각 행은 새 synthetic provider에서 시작해 한 출처 관측만 변경하고 `Decision::Hold`를 실제로 단언했다. Python 기대값은 기존 원본 suite 실행의 `hold`이며 Rust 실제값은 아래 케이스별 단언의 `Hold`다. `wrong intent installation`은 intent evidence의 설치 식별자만 `fixture-other`로 바꾸고 `ObservedInstallation` 및 요청 대상은 fixture 값으로 유지한다. 설치 자체가 틀린 V08 사례는 별도로 설치 관측만 변경한다.

| 원본 | 사례 | 단일 변경 | 기대 | Rust 실제 | Rust 테스트 사례 |
|---|---|---|---|---|---|
| V02 | missing intent | `observed.intent=null` | hold | Hold | `V02: missing intent` |
| V02 | intent unreadable | `observed.intent=unobservable` | hold | Hold | `V02: intent unreadable` |
| V02 | intent protection unknown | `observed.intent.protected=null` | hold | Hold | `V02: intent protection unknown` |
| V02 | wrong intent installation | `observed.intent.installation=fixture-other`; installation source unchanged | hold | Hold | `V02: wrong intent installation` |
| V02 | wrong intent configurationId | `observed.intent.configurationId=fixture-other` | hold | Hold | `V02: wrong intent configurationId` |
| V02 | wrong intent configurationRevision | `observed.intent.configurationRevision=fixture-other` | hold | Hold | `V02: wrong intent configurationRevision` |
| V02 | wrong intent scheduleId | `observed.intent.scheduleId=fixture-other` | hold | Hold | `V02: wrong intent scheduleId` |
| V02 | wrong intent jobPurpose | `observed.intent.jobPurpose=PLAN_CHECK` | hold | Hold | `V02: wrong intent jobPurpose` |
| V03 | missing revision | `observed.revision=null` | hold | Hold | `V03: missing revision` |
| V03 | revision unobservable | `observed.revision=unobservable` | hold | Hold | `V03: revision unobservable` |
| V03 | uncommitted revision | `observed.revision.committed=false` | hold | Hold | `V03: uncommitted revision` |
| V03 | revision for another configuration | `observed.revision.configurationId=fixture-other` | hold | Hold | `V03: revision for another configuration` |
| V03 | different committed revision | `observed.revision.configurationRevision=fixture-other` | hold | Hold | `V03: different committed revision` |
| V08 | missing installation | `observed.installation=null` | hold | Hold | `V08: missing installation` |
| V08 | installation unobservable | `observed.installation=unobservable` | hold | Hold | `V08: installation unobservable` |
| V08 | wrong installation | `observed.installation.id=fixture-other`; intent unchanged | hold | Hold | `V08: wrong installation` |
| V06 | retry uses stale installation | installation evidence carries prior scope | hold | Hold | `V06: retry uses stale installation` |
| V06 | retry uses stale intent | intent evidence carries prior scope | hold | Hold | `V06: retry uses stale intent` |
| V06 | retry uses stale revision | revision evidence carries prior scope | hold | Hold | `V06: retry uses stale revision` |

V04 (18 rows), V05 (9 rows), V06 interrupted/retry-four-source and stale-units rows, V07 (Python synthetic-report row), and V09 (2 rows) remain #15 follow-up or Python-only as shown in the 54-row table. Their Python results are not represented as Rust product verification. `cargo test --locked -p garmin-training-agent --lib` on this revision reports 22 passed, 0 failed, including the named case-by-case replay test.
