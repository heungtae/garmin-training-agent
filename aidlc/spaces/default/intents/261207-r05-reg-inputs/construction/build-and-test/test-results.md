# 실행 결과

| 명령 또는 확인 | 결과 |
|---|---|
| `python3 -B -m unittest discover -s tests/r05 -p test_registration_inputs.py -q` | 종료 0, 3개 통과. 합성 사례 54개와 개별 누락 회귀 10개 포함 |
| `uv run --no-project --with-requirements tests/u1_exchange/requirements.txt python -B -m unittest discover -s tests/u1_exchange -p 'test_*.py' -q` | 워크트리 내부 uv 캐시 사용, 종료 0, 43개 통과 |
| 동일 uv 환경에서 `python -B -m unittest discover -s tests/u1 -p 'test_*.py' -q` | 종료 0, 18개 통과 |
| `python3 -B -m unittest discover -s tests/u1 -p check_preserved_contracts.py -q` | 종료 0, 5개 통과 |
| `git diff --check` 및 배정 기준 커밋 대비 공유 경로 변경 확인 | 종료 0, 공유 경로 추적 변경과 신규 미추적 파일 0개 |

초기 시스템 Python 실행에서는 U1 교환의 `rfc8785` 누락으로 import 오류 6개, U1 구조에서 C01·C03 형식 검사 실패 2개가 발생했다. 기존 요구 파일을 사용하는 독립 uv 환경에서 두 묶음을 모두 재실행해 통과했다. 줄 단위 커버리지 목표는 설정되지 않았다.
