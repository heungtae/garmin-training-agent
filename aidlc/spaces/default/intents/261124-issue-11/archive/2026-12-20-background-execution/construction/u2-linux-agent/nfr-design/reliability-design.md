# 상태 보존 및 대조

[승인 원문](../../../../261115-garmin-design/construction/u2-linux-agent/nfr-design/reliability-design.md)과 [비기능 요구사항](../nfr-requirements/reliability-requirements.md)을 L01에 적용한다.

## 상태 보존 및 대조

상류 요구사항은 NFR5.3이다.

로컬 후보의 확정과 실제 OS 등록 관측은 각각 확인한다. 쓰기 오류나 중단 뒤에는 이전 유효본과 실제 등록을 재대조하고 일치한 범위만 완료로 표시한다. 제거는 신규 예약을 막고 진행 중 작업, 미확인 효과, 기존 데이터를 보존한다. 확인 범위의 변경은 재확인을 요구한다.
