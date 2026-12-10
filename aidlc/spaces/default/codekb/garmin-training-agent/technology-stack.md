# 기술 스택

제품 계약은 UTF-8 JSON 및 JSON Schema Draft 2020-12로 작성되었다. 자동 검사는 Python 표준 라이브러리 `unittest`, `json`, `hashlib`, `pathlib`와 `tests/u1/requirements.txt`의 `jsonschema[format]==4.19.2`를 사용한다. `referencing`은 직접 import하지만 별도 버전은 명시되어 있지 않다. 앱 런타임 Python 버전, 웹 프레임워크, 배포 및 저장소 런타임은 확인되지 않았다. Rust 패턴은 기존 `.gitignore`에 남아 있다.

## R-05 등록 입력 초점 분석

INS-001은 Linux의 Rust 프로그램을 요구한다. 승인된 R-05 설계는 systemd timer와 oneshot 관측을 요구한다. 현 분석에서 U2 런타임이나 도구 버전을 검증하지 않았다.
