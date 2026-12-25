# R-05 입력 명세 및 합성 검증 결과

- `registration-inputs.md`에 #12 보호된 영속 등록 의도, #14 확정 개정, #15 발행 판정과 통합 의존성을 기록했다.
- `tests/r05/registration-input-cases.json`은 V01–V09의 합성 입력과 예상 결과를 보관한다. `tests/r05/test_registration_inputs.py`는 판정 모델로 이를 실행하고 사례 및 검증 경계를 점검한다.
- `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s tests/r05 -p 'test_registration_inputs.py' -v` 실행에서 테스트 메서드 3개가 통과했다. V01–V09 판정 54개, 모든 변형에 대한 합성 데이터 값 검사, 필수 단위 기대값 10개의 개별 누락 회귀를 포함한다.
- 배정 기준 `f1be543cae6b74a11f106a4fddc55c5beb10bdeb` 기준으로 `git diff --exit-code` 및 `git ls-files --others --exclude-standard`를 `spec/`, `src/`, `tests/u1/`, `tests/u1_exchange/`에 실행했다. 변경된 추적 파일 및 새 미추적 파일은 0개였다.
- 추적성의 OK는 이번 합성 검증 범위에서의 근거를 가리킨다. 기존 U1 회귀는 Build and Test에 남겨 두었다.
- 실제 #12 보호 저장, #14 확정 개정 연결, #15 발행 및 일관성 보호, #11 제거, Ubuntu 관리자 환경 검증은 통합 인수 증거가 필요하다. 제품 경로와 기존 공유 계약은 수정하지 않았다.
