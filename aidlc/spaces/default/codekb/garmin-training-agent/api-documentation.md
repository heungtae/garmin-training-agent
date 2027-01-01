# API 및 계약 표면

## 현재 코드의 외부 API

`activity_collection.rs`는 `https://personal.connectapi.garmin.com`에 토큰 발급 POST, 운동 목록 GET(`start`, `limit`), ID별 운동 상세 GET을 호출한다. 키와 bearer는 민감 header로 전달하고 redirect는 따르지 않는다. 데이터 본문은 오류 내용에 넣지 않으며 목록·상세 결과는 메모리에서 호출자에게 반환한다.

이 코드는 사용자 스포츠 필터, 장기 저장, 예약, Drive/GitHub 게시나 Garmin 원천 삭제·수정 감지를 제공하지 않는다. 빈 페이지는 `EndUnverified`다. 로컬 요청 한도는 Garmin의 보장이 아니다.

## 내부 계약

- `collect(api_key, start_offset, limits)`는 부분 결과와 오류 분류를 제공한다. `next_offset`은 내구성 있는 복구 cursor라는 보장이 없다.
- `spec/u1/registry.json`은 common·C01~C08과 C03 Detail fragment의 고정 로컬 등록부다. LLM 요청·응답·평가 스키마는 별도 U2 보존 등록부에 있다.
- Python `validate_document`, `validate_analysis`, `validate_projection`, `validate_plan` 등은 전달된 문서와 정책·증거를 검증한다. 이 함수들의 존재는 외부 서비스의 실행 적격성을 뜻하지 않는다.
- `validate_projection`은 현행 동의와 데이터 주체, 정책 digest, 허용 필드, 연결된 모든 소비 경로의 권한과 내용 분류 근거를 검사한다. `validate_plan_declaration`은 구조·결합 검증 후에도 `APPROVAL_PROFILE_UNQUALIFIED`를 반환한다.
- CLI는 `install`, `init`, `run`, `stop`, `remove` 운영 표면을 제공한다. 수집 함수 호출은 현재 CLI 실행 경로에 연결돼 있지 않다.

## 주의

이 문서는 현재 코드의 표면을 기록하며, 외부 Garmin Swagger 전체를 대체하지 않는다. 실제 API 변경과 문서 갱신은 설계 단계에서 공식 자료를 확인해야 한다.
