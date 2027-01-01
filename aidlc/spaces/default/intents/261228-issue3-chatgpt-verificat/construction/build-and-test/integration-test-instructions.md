# 합성 통합 시험

입력: [계획](../code-generation/code-generation-plan.md), [단위 시험 지침](../code-generation/unit-test-instructions.md), [코드 요약](../code-generation/code-summary.md).

```bash
python3 -m unittest discover -s tests/issue3 -p 'test_probe.py' -v
```

표준 `unittest`와 모의 연결을 사용한다. 합성 연결에서 응답 유실 후 중복 쓰기·정리 차단과 정상 완료를 검증한다. 이 명령에는 단위 및 경계 테스트가 함께 포함되어 중복 실행·집계하지 않는다. 별도 수치 커버리지 하한은 없다. 실제 Drive 관측은 [직접 확인](../code-generation/direct-verification.md)을 참조하며 모의 시험과 구분한다.
