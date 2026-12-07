# Integration Test Instructions

지정 의존성을 설치한 가상환경에서 저장소 루트를 기준으로 실행한다.

```bash
python3 -B -m unittest discover -s tests/u1_exchange -p test_exchange_integration.py -v
```

C01/C02 고정 fixture, 구조→투영→분석 연결, 구조를 통과한 의미 변조 거절, 동시 판정의 일관성과 입력 불변성을 합성 데이터로 검증한다. 전체 S02 검사에서 이 명령의 네 테스트도 실행되므로 총계에 중복 합산하지 않는다. Standard와 refactor 정책에 따라 로컬 경계를 검사하며 지정 라인 커버리지 하한은 없다.
