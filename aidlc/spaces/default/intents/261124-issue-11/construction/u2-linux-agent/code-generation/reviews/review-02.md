## Review

**Verdict:** NOT-READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-11-28T11:35:28Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Critical | crates/u2-linux-agent/src/operation_control/systemd.rs > observe_unit 및 block_new_runs | 관리자 제거가 고정 이름·FragmentPath·Triggers만으로 타이머를 관리 대상으로 간주하고 `disable --now`를 실행한다. 설치 코드는 이 등록의 소유 근거를 만들지 않으며 실제 unit과 drop-in 내용도 검사하지 않는다. systemd의 `Also=` 비활성화 범위가 연결된 등록으로 확대될 수 있어 사용자 확인 대상 밖에 변경이 생길 수 있다. | 소유 및 유효 구성 근거가 확인된 등록만 변경한다. 실제 OS 작업의 변경 대상이 확인된 타이머로 제한되는지 검증하고, 관련 없는 unit 또는 추가 연계 동작이 발견되면 무변경으로 보류하는 회귀 시험을 추가한다. | Resolved (reviewer) |
| R-02 | Major | crates/u2-linux-agent/src/main.rs > remove_installed 및 scope_token | 확인 값에 바이너리 유무와 타이머 상태 유형만 포함된다. 미리보기 후 바이너리가 재설치되거나 같은 이름·상태의 등록이 바뀌어도 확인 값이 같다. 확인된 인스턴스가 아닌 현재 관측으로 새 요청을 구성해 적용한다. | 확인 값을 설치 인스턴스와 승인 범위의 실제 등록 식별 정보에 결합한다. 이전 미리보기 이후 동일 상태 유형의 대상 교체가 발생하면 아무것도 변경하기 전에 다시 확인하게 한다. | Resolved (reviewer) |
| R-03 | Major | crates/u2-linux-agent/src/main.rs > remove_installed 및 crates/u2-linux-agent/src/operation_control.rs > remove | 확인 범위와 부분 효과가 메모리에만 있다. 첫 타이머에 효과가 적용된 뒤 다음 관측이나 중단이 실패하면 동일 오류를 반환하고 어떤 범위가 이미 처리됐는지 알려주지 않는다. 프로세스 중단 후에도 원 확인 범위와 현재 등록 결과를 비교할 수 없어 승인된 L01의 복구 근거가 남지 않는다. | 고정 범위의 의도를 OS 변경 전에 기록하고, 부분 적용이나 중단 뒤 관측 결과를 원 의도와 대조한다. 적용·미완료·미확인 범위를 안전하게 안내하고 중단 전후 재시도 회귀 시험을 추가한다. | Resolved (reviewer) |
| R-04 | Major | crates/u2-linux-agent/src/main.rs > runtime 및 remove_installed | 설치·제거는 관리자 디렉터리를 잠그지만 초기화는 다른 데이터 디렉터리만 잠근다. 초기화가 설치 확인을 끝낸 뒤 제거가 바이너리를 지우고, 초기화는 그 뒤 상태를 쓰고 성공할 수 있다. 기존 테스트는 초기화끼리 경쟁하는 경우만 다룬다. | 관리 작업과 일반 사용자 초기화의 상태 변경이 서로 직렬화되게 하거나, 동일 설치 인스턴스인지 상태 확정 시 검증해 제거와 경합한 초기화의 성공을 차단한다. 별도 프로세스의 제거·초기화 중첩을 검증한다. | Resolved (reviewer) |
| R-05 | Critical | crates/u2-linux-agent/src/operation_control/systemd.rs > Systemd::observe·block_new_runs 및 crates/u2-linux-agent/src/main.rs > inspect_removal_scope | 실행 파일만 있는 설치는 제거할 수 있다. 타이머나 서비스가 하나라도 존재하면 실제 CLI는 제거를 항상 보류하며, 소유 범위가 확인된 등록의 신규 실행을 중단하는 실행 경로가 없다. FR1.1·AC1.2.1과 승인 구현 계획은 이 경로를 요구한다. 기존 대역 시험은 실제 CLI가 호출하지 않는 일반화된 제거 함수를 테스트한다. | 기존 설계에 따라 L01이 소유 및 구성 근거를 확인할 수 있는 등록만 대상으로 삼고, 확인된 범위의 신규 실행을 차단하는 실제 CLI 경로를 구현·검증한다. 소유나 영향이 미확인이면 계속 보류한다. 해당 경로를 후속 범위로 바꾸는 경우 명시적인 범위 결정을 받고 인수 근거를 갱신한다. | New |
| R-06 | Minor | aidlc/spaces/default/intents/261124-issue-11/construction/u2-linux-agent/code-generation/code-summary.md > 사용 및 안전 경계 | 앞부분은 기본 제거가 두 제품 타이머의 신규 실행을 중단한다고 설명하지만, 재진입 설명과 현재 CLI는 읽기 전용 관측만 수행한다. | 현재 코드에 맞춰 사용 설명과 추적 증거를 정리한다. 공통 함수 대역의 등록 중단과 현재 CLI의 보류 결과를 구분한다. | New |

> R-01 Reviewer note: 실제 systemd 경로에서 변경 명령을 제거했다. 소유가 확인되지 않은 기존 등록은 읽기 전용으로 관측하고 보류한다.

> R-01 Earlier decision: Accepted risk

> R-02 Reviewer note: 실행 파일 제거의 확인 값을 장치·inode·ctime으로 설치 인스턴스에 결합했다. 기존 등록이 있는 경우는 확인 값을 발급하거나 적용하지 않는다.

> R-02 Earlier decision: Accepted risk

> R-03 Reviewer note: 실행 파일을 지우기 전에 설치 인스턴스에 결합된 의도를 기록하고 동기화한다. 중단 뒤에 같은 의도를 다시 열어 실행 파일 상태를 재대조한다. 제거의 등록 범위 공백은 아래 별도 발견에 기록했다.

> R-03 Earlier decision: Accepted risk

> R-04 Reviewer note: 일반 사용자 초기화와 관리자 제거가 같은 설치 디렉터리 잠금을 사용한다. 일반 실행은 잠금 확보 뒤 보류 의도와 현재 설치를 다시 확인한다. 실제 권한 조합에서의 CLI 경합은 미검증이다.

> R-04 Earlier decision: Accepted risk

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| cargo test --locked --offline -p garmin-training-agent | PASS, 단위 18개 및 CLI 4개 | 고정 1.93.1 워크트리 도구로 다시 실행했다. 교체 인스턴스, 제거 의도 재열기, 프로세스 잠금 및 미입증 등록 보류를 합성 또는 작업트리 시험으로 확인했다. |
| git diff --exit-code 1d0205c8b408a1ea298a19465e70320d87885157 -- spec/u1 tests/u1 | PASS, 종료 코드 0 | 병합 기준 대비 U1 파일 변경이 없다. 이 검토에서 U1 회귀는 다시 실행하지 않았다. |
| 실제 관리자 설치 및 등록 중단 | 미실행 | 실제 호스트를 변경하지 않았다. 소스에서 확인된 등록 중단 경로 부재는 실환경 적격성과 별개의 인수 공백이다. |

### Summary

실행 파일 제거의 안전성은 보완됐다. 확인된 예약의 신규 실행 중단은 실제 구현 경로에 없고, 따라서 FR1.1의 해당 부분은 충족하지 않는다. Ubuntu 관리자 종단 검증도 미실행 상태다.
