# 구성요소 목록

## CLI
설치·초기화·백그라운드 시작/중지·확인된 제거를 처리한다. `main.rs`와 운영 제어에 의존한다.

## 계약 소비
Rust의 `contract_consumer.rs`가 로컬 C01 manifest와 고정 스키마·fixture digest를 대조한다. 실제 배포 manifest 적격성은 별도다.

## Garmin 수집
미커밋 `activity_collection.rs`가 Personal API 토큰·목록·상세를 제한적으로 읽고 부분 상태를 반환한다. CLI와 저장소에는 아직 연결되지 않았다.

## U1 교환 검증
Python `documents`, `numeric_period`, `analysis`, `projection`, `plans`와 `spec/u1`이 교환 문서의 구조·의미·정책·계획을 검증한다.

## 운영 및 등록 입력
Ubuntu 호스트·설치, 프로세스 신원, 생명주기와 제거 경계를 다룬다. 등록 입력의 실제 관측 경계는 unavailable이면 Hold다.

## 기타 U2 소유 경계
분석 게시, Calendar, 정책, 계획 수신 및 평가는 주석 수준의 모듈이며 실제 외부 어댑터가 아니다.
