# 기술 스택

제품 계약은 UTF-8 JSON 및 JSON Schema Draft 2020-12로 작성되었다. 자동 검사는 Python 표준 라이브러리 `unittest`, `json`, `hashlib`, `pathlib`와 `tests/u1/requirements.txt`의 `jsonschema[format]==4.19.2`를 사용한다. `referencing`은 직접 import하지만 별도 버전은 명시되어 있지 않다. 교환 검증의 `tests/u1_exchange/requirements.txt`는 구조 검사 의존성을 재사용하고 `rfc8785==0.1.4`를 추가한다. 별도의 Python 제품 배포 런타임은 이번 조사에서 확인하지 않았다.

SRS DEC-001은 설치형 프로그램을 Rust로 지정한다. 참조 `fe461ab`에는 Cargo 작업공간 및 도구 체인 선언이 있다. 현재 기준선의 Python 교환 검증과 Rust U2 기반은 경로와 역할이 구분된다.
