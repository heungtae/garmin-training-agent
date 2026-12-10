# 기술 스택

제품 계약은 UTF-8 JSON 및 JSON Schema Draft 2020-12로 작성되었다. 자동 검사는 Python 표준 라이브러리 `unittest`, `json`, `hashlib`, `pathlib`와 `tests/u1/requirements.txt`의 `jsonschema[format]==4.19.2`를 사용한다. `referencing`은 직접 import하지만 별도 버전은 명시되어 있지 않다. 앱 런타임 Python 버전, 웹 프레임워크, 배포 및 저장소 런타임은 확인되지 않았다. Rust 패턴은 기존 `.gitignore`에 남아 있다.

## R-05 기술 요구와 증거

요구사항 DEC-001 및 INS-001은 Linux 설치형 Rust 프로그램을 요구한다. README의 초기 안내와 달리 이는 요구사항에 기록된 결정이다. 해당 문서만으로 Rust 빌드, 설치 서비스 또는 systemd 단위 구현을 확인할 수 없다.
