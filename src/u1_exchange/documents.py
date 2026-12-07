"""고정 U1 스키마를 사용하는 로컬 교환 문서 검증."""

from copy import deepcopy
from dataclasses import dataclass, field
from functools import cache
from hashlib import sha256
import json
import math
from pathlib import Path

from jsonschema import Draft202012Validator
from referencing import Registry, Resource
import rfc8785


SPEC = Path(__file__).resolve().parents[2] / "spec/u1"
SCHEMA_PREFIX = "urn:gta:contract:"
DETAIL_ID = f"{SCHEMA_PREFIX}C03:1.0.0#/$defs/Detail"
SCHEMAS = {
    f"{SCHEMA_PREFIX}{name}:1.0.0": f"{name}.schema.json"
    for name in ("common", *(f"C{i:02}" for i in range(1, 9)))
}


class ValidationError(ValueError):
    def __init__(self, code, field_path=None):
        self.code = code
        self.field_path = field_path
        super().__init__(code, field_path)


@dataclass(frozen=True)
class InputLimits:
    max_bytes: int
    max_depth: int


@dataclass(frozen=True)
class Document:
    schema_id: str
    _body: dict = field(repr=False)
    digest: str

    @property
    def body(self):
        return deepcopy(self._body)


def _check_depth(data, limit):
    depth = 0
    quoted = escaped = False
    for character in data:
        if quoted:
            if escaped:
                escaped = False
            elif character == "\\":
                escaped = True
            elif character == '"':
                quoted = False
        elif character == '"':
            quoted = True
        elif character in "{[":
            depth += 1
            if depth > limit:
                raise ValidationError("RESOURCE_LIMIT")
        elif character in "}]":
            depth -= 1


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValidationError("DATA_INVALID")
        result[key] = value
    return result


def _finite_number(token):
    number = float(token)
    if not math.isfinite(number):
        raise ValidationError("DATA_INVALID")
    return number


def _integer(token):
    if len(token.lstrip("-")) <= 16:
        number = int(token)
        if abs(number) < 2**53:
            return number
    return _finite_number(token)


def _parse(raw, limits):
    if not isinstance(limits, InputLimits) or any(
        type(value) is not int or value <= 0
        for value in (limits.max_bytes, limits.max_depth)
    ):
        raise ValidationError("DEPENDENCY_UNQUALIFIED")
    if not isinstance(raw, bytes):
        raise ValidationError("DATA_INVALID")
    if len(raw) > limits.max_bytes:
        raise ValidationError("RESOURCE_LIMIT")
    try:
        data = raw.decode("utf-8-sig")
        _check_depth(data, limits.max_depth)
        body = json.loads(
            data, object_pairs_hook=_unique_object, parse_constant=_finite_number,
            parse_float=_finite_number, parse_int=_integer,
        )
    except (UnicodeError, json.JSONDecodeError):
        raise ValidationError("DATA_INVALID") from None
    except RecursionError:
        raise ValidationError("RESOURCE_LIMIT") from None
    if not isinstance(body, dict):
        raise ValidationError("DATA_INVALID")
    return body


def document_digest(body):
    try:
        return "sha256:" + sha256(rfc8785.dumps(body)).hexdigest()
    except (rfc8785.CanonicalizationError, UnicodeError):
        raise ValidationError("DATA_INVALID") from None
    except RecursionError:
        raise ValidationError("RESOURCE_LIMIT") from None


def _schema_fields(schema):
    if isinstance(schema, dict):
        yield from schema.get("properties", {})
        for node in schema.values():
            yield from _schema_fields(node)
    elif isinstance(schema, list):
        for node in schema:
            yield from _schema_fields(node)


@cache
def _fixed_registry():
    manifest = json.loads((SPEC / "registry.json").read_text(encoding="utf-8"))
    entries = manifest["schemas"]
    inventory = {entry["id"]: entry["file"] for entry in entries}
    if len(entries) != len(SCHEMAS) or inventory != SCHEMAS or manifest["fragments"] != [DETAIL_ID]:
        raise ValidationError("DEPENDENCY_UNQUALIFIED")
    resources = {}
    fields = set()
    for identifier, filename in SCHEMAS.items():
        schema = json.loads((SPEC / filename).read_text(encoding="utf-8"))
        if schema["$id"] != identifier:
            raise ValidationError("DEPENDENCY_UNQUALIFIED")
        resources[identifier] = Resource.from_contents(schema)
        fields.update(_schema_fields(schema))
    return Registry().with_resources(resources.items()), frozenset(fields)


def validate_document(raw, schema_id, limits, *, release_fixtures=None):
    """전송·구조를 검사하고 등록된 문서의 전체 JCS digest를 계산한다."""
    body = _parse(raw, limits)
    if not isinstance(schema_id, str) or (schema_id not in SCHEMAS and schema_id != DETAIL_ID):
        raise ValidationError("DATA_INVALID", "schemaVersion")
    registry, fields = _fixed_registry()
    validator = Draft202012Validator(
        {"$ref": schema_id}, registry=registry,
        format_checker=Draft202012Validator.FORMAT_CHECKER,
    )
    error = next(validator.iter_errors(body), None)
    if error is not None:
        path = ".".join(str(part) if part in fields or type(part) is int else "*"
                        for part in error.absolute_path)
        raise ValidationError("DATA_INVALID", path or None)
    digest = document_digest(body)
    if schema_id in (f"{SCHEMA_PREFIX}C01:1.0.0", f"{SCHEMA_PREFIX}C02:1.0.0"):
        _validate_release(body, registry, release_fixtures)
    return Document(schema_id, body, digest)


def _validate_release(body, registry, fixtures):
    contracts = body["contracts"]
    expected = {f"C{index:02}" for index in range(3, 9)}
    if len(contracts) != len(expected) or {item["contractId"] for item in contracts} != expected:
        raise ValidationError("DATA_INVALID", "contracts")
    common = registry.contents(f"{SCHEMA_PREFIX}common:1.0.0")
    if body["commonDigest"] != document_digest(common):
        raise ValidationError("CONTENT_MISMATCH", "commonDigest")
    names = {
        "ANALYSIS", "POLICY", "PLAN", "DECLARATION", "DISPOSITION", "RECEIPT",
        "POLICY_DISTANCE_ONLY", "ANALYSIS_DISTANCE_ONLY", "ANALYSIS_PARTITIONED",
        "DETAIL_0", "DETAIL_1",
    }
    if fixtures is None or fixtures.keys() != names:
        raise ValidationError("DEPENDENCY_UNQUALIFIED", "contracts.fixturesDigest")
    fixture_digest = document_digest(fixtures)
    for item in contracts:
        identifier = f"{SCHEMA_PREFIX}{item['contractId']}:1.0.0"
        if item["schemaId"] != identifier or item["schemaDigest"] != document_digest(registry.contents(identifier)):
            raise ValidationError("CONTENT_MISMATCH", "contracts")
        if item["fixturesDigest"] != fixture_digest:
            raise ValidationError("CONTENT_MISMATCH", "contracts.fixturesDigest")
