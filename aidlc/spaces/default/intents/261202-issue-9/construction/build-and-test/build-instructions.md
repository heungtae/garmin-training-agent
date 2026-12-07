# Build Instructions

저장소 루트의 Python 가상환경에서 `python3 -m pip install -r tests/u1_exchange/requirements.txt`로 테스트 의존성을 설치한다. 실제 실행은 intent 아래 무시되는 `.aidlc-test-venv`를 사용했다. 환경 변수나 로컬 서비스는 필요하지 않다.

```bash
python3 -m pip check
python3 -B -c 'import ast; from pathlib import Path; paths = sorted(Path("src/u1_exchange").glob("*.py")); assert len(paths) == 5; [ast.parse(p.read_text(encoding="utf-8"), filename=str(p)) for p in paths]; print(f"Parsed {len(paths)} modules")'
```

이 Python 모듈은 패키지 번들링 단계가 없다. 모듈 구문과 의존성을 검사하고 테스트에서 실제 import와 경계 동작을 확인한다. 날짜 형식 검사가 실패하면 지정 jsonschema의 format extras 설치를 확인한다.
