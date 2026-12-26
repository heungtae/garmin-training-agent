## Review

**Verdict:** NOT-READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-11-27T04:48:01Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Critical | crates/u2-linux-agent/src/operation_control/systemd.rs > observe_unit 및 block_new_runs | 관리자 제거가 고정 이름·FragmentPath·Triggers만으로 타이머를 관리 대상으로 간주하고 `disable --now`를 실행한다. 설치 코드는 이 등록의 소유 근거를 만들지 않으며 실제 unit과 drop-in 내용도 검사하지 않는다. systemd의 `Also=` 비활성화 범위가 연결된 등록으로 확대될 수 있어 사용자 확인 대상 밖에 변경이 생길 수 있다. | 소유 및 유효 구성 근거가 확인된 등록만 변경한다. 실제 OS 작업의 변경 대상이 확인된 타이머로 제한되는지 검증하고, 관련 없는 unit 또는 추가 연계 동작이 발견되면 무변경으로 보류하는 회귀 시험을 추가한다. | New |
| R-02 | Major | crates/u2-linux-agent/src/main.rs > remove_installed 및 scope_token | 확인 값에 바이너리 유무와 타이머 상태 유형만 포함된다. 미리보기 후 바이너리가 재설치되거나 같은 이름·상태의 등록이 바뀌어도 확인 값이 같다. 확인된 인스턴스가 아닌 현재 관측으로 새 요청을 구성해 적용한다. | 확인 값을 설치 인스턴스와 승인 범위의 실제 등록 식별 정보에 결합한다. 이전 미리보기 이후 동일 상태 유형의 대상 교체가 발생하면 아무것도 변경하기 전에 다시 확인하게 한다. | New |
| R-03 | Major | crates/u2-linux-agent/src/main.rs > remove_installed 및 crates/u2-linux-agent/src/operation_control.rs > remove | 확인 범위와 부분 효과가 메모리에만 있다. 첫 타이머에 효과가 적용된 뒤 다음 관측이나 중단이 실패하면 동일 오류를 반환하고 어떤 범위가 이미 처리됐는지 알려주지 않는다. 프로세스 중단 후에도 원 확인 범위와 현재 등록 결과를 비교할 수 없어 승인된 L01의 복구 근거가 남지 않는다. | 고정 범위의 의도를 OS 변경 전에 기록하고, 부분 적용이나 중단 뒤 관측 결과를 원 의도와 대조한다. 적용·미완료·미확인 범위를 안전하게 안내하고 중단 전후 재시도 회귀 시험을 추가한다. | New |
| R-04 | Major | crates/u2-linux-agent/src/main.rs > runtime 및 remove_installed | 설치·제거는 관리자 디렉터리를 잠그지만 초기화는 다른 데이터 디렉터리만 잠근다. 초기화가 설치 확인을 끝낸 뒤 제거가 바이너리를 지우고, 초기화는 그 뒤 상태를 쓰고 성공할 수 있다. 기존 테스트는 초기화끼리 경쟁하는 경우만 다룬다. | 관리 작업과 일반 사용자 초기화의 상태 변경이 서로 직렬화되게 하거나, 동일 설치 인스턴스인지 상태 확정 시 검증해 제거와 경합한 초기화의 성공을 차단한다. 별도 프로세스의 제거·초기화 중첩을 검증한다. | New |

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| cargo test --locked --offline -p garmin-training-agent | PASS, 단위 15개 및 CLI 4개 | 고정 Rust 1.93.1 워크트리 도구로 재실행했다. 제거 대역은 고정 타이머의 systemd 관리 연계와 실제 unit 소유권을 시험하지 않는다. |
| sensor-traceability | PASS, 21개 연결, findings_count=0 | 추적 형식은 통과했다. 안전 경계의 충족은 별도 검토 결과를 따른다. |
| 소스 manifest 및 #8 변경 비교 | PASS, 선언 18개 존재, spec/u1·tests/u1 변경 없음 | U1 소스 보존을 확인했다. 이번 검토에서 U1 회귀를 재실행하지 않았다. |

### Summary

일곱 소유 모듈과 병합된 U1 계약 파일은 유지됐다. 실제 관리자 제거의 영향 제한과 승인·복구 결합이 확인돼야 한다. 관리자 설치, 실제 타이머 변경 및 Ubuntu 종단 시험은 수행하지 않았다.
