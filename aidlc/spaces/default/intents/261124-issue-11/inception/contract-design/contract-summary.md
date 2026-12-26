# #11 Contract Design 요약

- 기준: 승인된 #11 작업 단위·도메인 구성과 기존 승인 U1 계약 C01.
- 적용 입력: [승인된 단위 정의](../units-generation/unit-of-work.md), [단위 의존성 및 #8 고정 근거](../units-generation/unit-of-work-dependency.md).
- 결정: C01을 그대로 소비한다. 이번 작업은 C01의 버전, 필드, 의미 또는 fixture를 변경하지 않는다. 로컬 CLI는 사람을 위한 사용자 인터페이스이며 외부 API 계약으로 명세하지 않는다.
- 범위: 정식 계약 1개, 변경 0개. #11 내부 단위 간 경계는 없다. 네트워크 API나 예약 관리 계약을 새로 만들지 않는다.

## 계약 목록

| # | Provider Unit | Consumer | Mechanism | Owner |
|---|---|---|---|---|
| C01 | U1 `u1-exchange-spec` | U2 `u2-linux-agent` | 고정 버전 공유 명세와 합성 사례 배포 | U1 |

CLI 명령은 OperationControl을 조작하는 로컬 사용자 흐름이다. 명령 이름, 인자, 출력과 종료 코드는 사용자 인터페이스 설계 및 구현에서 정하며 이번 단계의 외부 API 명세에 포함하지 않는다. systemd 서비스·타이머 등록·검증과 후속 예약 기능은 이 계약 목록에 없다.

## C01 — 고정 교환 명세 배포

U2는 #8 병합 기준의 C01 1.0.0 manifest를 읽고, manifest가 참조하는 C03–C08 스키마와 합성 fixture의 ID·digest를 검증한다. U1이 명세와 release를 소유하고 U2는 소비자다. 레지스트리의 URI는 로컬 고정 registry로 해석하며 런타임 원격 fetch를 뜻하지 않는다.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "urn:gta:contract:C01:1.0.0",
  "type": "object",
  "properties": {
    "schemaVersion": { "const": "1.0.0" },
    "releaseId": { "$ref": "urn:gta:contract:common:1.0.0#/$defs/Id" },
    "createdAt": { "$ref": "urn:gta:contract:common:1.0.0#/$defs/Timestamp" },
    "commonDigest": { "$ref": "urn:gta:contract:common:1.0.0#/$defs/Digest" },
    "contracts": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "contractId": { "enum": ["C03", "C04", "C05", "C06", "C07", "C08"] },
          "schemaId": { "type": "string", "format": "uri" },
          "schemaDigest": { "$ref": "urn:gta:contract:common:1.0.0#/$defs/Digest" },
          "fixturesDigest": { "$ref": "urn:gta:contract:common:1.0.0#/$defs/Digest" }
        },
        "required": ["contractId", "schemaId", "schemaDigest", "fixturesDigest"],
        "additionalProperties": false
      },
      "minItems": 6
    }
  },
  "required": ["schemaVersion", "releaseId", "createdAt", "commonDigest", "contracts"],
  "additionalProperties": false
}
```

Authoritative bytes remain in [`spec/u1/C01.schema.json`](../../../../../../../spec/u1/C01.schema.json), registered by [`spec/u1/registry.json`](../../../../../../../spec/u1/registry.json). This inline block is a readable contract view; implementation and digest verification use those pinned files and the preserved-contract check.

## 소유권과 호환성

- U1 owns C01, its referenced schemas and release fixtures. U2 consumes a pinned version and does not edit shared contract files under #11.
- A change to an existing field, enum, reference, digest rule or version is breaking and requires an explicit shared-contract change proposal and approval before implementation.
- Additive evolution must use a new approved version and preserve old consumers; consumers must not infer success from unknown fields. C01 forbids additional properties in its defined objects, so changing that rule is not an implicit additive change.
- No new contract is defined for local CLI, internal component calls, process management, scheduling or systemd.

## 미결 항목

| Contract | Question | Blocks |
|---|---|---|
| C01 | 제공 환경에서 고정 registry와 합성 fixture의 파일 존재·digest를 검증할 수 있는가? | C01의 실제 실행 검증 증거. 구현은 승인 파일을 변경하지 않고 소비할 수 있음 |

CLI 사용자 인터페이스의 구체 명령과 출력은 향후 기능 설계에서 결정한다. 목적별 예약·로그아웃·재부팅·절전 복귀의 계약은 후속 요구다.
