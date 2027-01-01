# 빌드 및 환경

입력: [계획](../code-generation/code-generation-plan.md), [단위 시험 지침](../code-generation/unit-test-instructions.md), [코드 요약](../code-generation/code-summary.md). Python 3 표준 라이브러리는 합성 검증에 사용하며 별도 자격증명은 필요 없다. 기존 U1 테스트의 의존성은 `tests/u1_exchange/requirements.txt`에 명시되어 있다.

```bash
python3 -m py_compile scripts/issue3_probe.py tests/issue3/test_probe.py
```

```bash
cargo build --workspace
```

두 명령은 2026-12-29 성공했다. 시스템 Python에는 `rfc8785` 및 완전한 format 검증 의존성이 없어 기본 환경에서는 기존 U1 검증이 실패했다. 프로젝트가 고정한 의존성을 `uv run --no-project` 격리 환경에 준비한 뒤 기존 Python 테스트가 통과했다. Rust 테스트는 제한 없는 실행 환경에서 통과했다. 실제 사용자 데이터·자격증명은 사용하지 않는다.
