# 기술 스택

제품 계약은 UTF-8 JSON 및 JSON Schema Draft 2020-12로 작성되었다. 자동 검사는 Python 표준 라이브러리 `unittest`, `json`, `hashlib`, `pathlib`와 `tests/u1/requirements.txt`의 `jsonschema[format]==4.19.2`를 사용한다. `referencing`은 직접 import하지만 별도 버전은 명시되어 있지 않다. 앱 런타임 Python 버전, 웹 프레임워크, 배포 및 저장소 런타임은 확인되지 않았다. Rust 패턴은 기존 `.gitignore`에 남아 있다.
