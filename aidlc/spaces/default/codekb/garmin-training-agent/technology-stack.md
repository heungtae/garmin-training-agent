# 기술 스택

## 현재 기준 커밋 확인

SRS DEC-001은 Linux 설치 프로그램에 Rust를 지정한다. #11 참조의 1.93.1 도구체인 및 edition 2024 설정은 현재 기준 커밋에 추적되지 않는다.

제품 계약은 UTF-8 JSON 및 JSON Schema Draft 2020-12로 작성되었다. 자동 검사는 Python 표준 라이브러리 `unittest`, `json`, `hashlib`, `pathlib`와 `tests/u1/requirements.txt`의 `jsonschema[format]==4.19.2`를 사용한다. `referencing`은 직접 import하지만 별도 버전은 명시되어 있지 않다. 앱 런타임 Python 버전, 웹 프레임워크, 배포 및 저장소 런타임은 확인되지 않았다. Rust 패턴은 기존 `.gitignore`에 남아 있다.
