# 작업 단위 의존성

```yaml
units:
  - name: u2-linux-agent
    kind: service
    depends_on: []
```

이 인텐트에는 U2 한 단위가 있으므로 단위 간 병렬 개발 경로나 내부 통합 인터페이스가 없다. 외부 선행은 #8을 병합한 기준 커밋 `1d0205c8b408a1ea298a19465e70320d87885157`의 U1 교환 스키마·규범·합성 검증 하네스다. 재현 경로는 고정 레지스트리 [`spec/u1/registry.json`](../../../../../../../spec/u1/registry.json)과 보존 검증 [`tests/u1/check_preserved_contracts.py`](../../../../../../../tests/u1/check_preserved_contracts.py)다. U2는 기존 계약을 소비하며 U1과 공통 도메인 쓰기 권한을 공유하지 않는다. 구체 연결은 [승인 계약 요약](../../../261115-garmin-design/inception/contract-design/contract-summary.md)과 [도메인 구성](../domain-design/components.md)을 적용한다.
