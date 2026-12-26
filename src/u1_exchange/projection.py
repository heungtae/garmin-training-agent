"""신뢰된 소비 경로와 현재 동의에 대한 C03 투영 검증."""

from dataclasses import dataclass

from .analysis import ANALYSIS_ID
from .documents import DETAIL_ID, SCHEMA_PREFIX, ValidationError


POLICY_ID = f"{SCHEMA_PREFIX}C04:1.0.0"
MINIMUM = frozenset({"analysis.metadata", "summary.period", "activity.date", "activity.sport"})
ANALYSIS_FIELDS = MINIMUM | {
    "activity.distance", "activity.duration", "activity.intensity", "activity.heartRate", "summary.totals",
}
WITHHELD = {"state": "withheld", "quantity": None, "sourceRef": None, "calculationBasis": None}
ROUTE_FIELDS = ("service", "purpose", "targetAlias")


@dataclass(frozen=True)
class ConsentEvidence:
    subject_ref: str
    policy_digest: str
    state: str


def _route(body):
    return tuple(body[field] for field in ROUTE_FIELDS)


def _check_consent(policy, consent):
    if consent is None or consent.subject_ref != policy.body["subjectRef"]:
        raise ValidationError("POLICY_UNVERIFIED", "subjectRef")
    if consent.policy_digest != policy.digest or consent.state == "STALE":
        raise ValidationError("POLICY_STALE", "projection.policyDigest")
    if policy.body["state"] == "REVOKED" or consent.state == "REVOKED":
        raise ValidationError("PERMISSION_DENIED", "grants")
    if policy.body["state"] != "ACTIVE" or consent.state != "CURRENT":
        raise ValidationError("POLICY_UNVERIFIED", "grants")


def _check_withheld(analysis, allowed):
    if "extensions" in analysis:
        raise ValidationError("PERMISSION_DENIED", "extensions")
    visible = {
        "distance": "activity.distance" in allowed,
        "duration": "activity.duration" in allowed,
        "heartRate": "activity.heartRate" in allowed,
    }
    visible["pace"] = visible["speed"] = (
        visible["distance"] and visible["duration"] and "activity.intensity" in allowed
    )
    for activity in analysis["activities"]:
        for field, permitted in visible.items():
            if not permitted and activity["metrics"][field] != WITHHELD:
                raise ValidationError("PERMISSION_DENIED", f"activities.metrics.{field}")
    rows = analysis.get("summaryBySport", [])
    if rows and "summary.totals" not in allowed:
        raise ValidationError("PERMISSION_DENIED", "summaryBySport")
    for row in rows:
        for field in ("distance", "duration"):
            if not visible[field] and row[field] != WITHHELD:
                raise ValidationError("PERMISSION_DENIED", f"summaryBySport.{field}")


def validate_projection(analysis, policy, configured_routes, connected_routes, consent, *,
                        details=(), cleared_content_digests=frozenset()):
    if analysis.schema_id != ANALYSIS_ID or policy.schema_id != POLICY_ID:
        raise ValidationError("DATA_INVALID", "documentType")
    _check_consent(policy, consent)
    body = analysis.body
    projection = body["projection"]
    if policy.body["subjectRef"] != body["subjectRef"]:
        raise ValidationError("PERMISSION_DENIED", "subjectRef")
    if projection["policyDigest"] != policy.digest:
        raise ValidationError("POLICY_STALE", "projection.policyDigest")
    paths = projection["allowedFieldPaths"]
    allowed = set(paths)
    if not MINIMUM <= allowed <= ANALYSIS_FIELDS or paths != sorted(allowed):
        raise ValidationError("PERMISSION_DENIED", "projection.allowedFieldPaths")
    routes = set(configured_routes) | set(connected_routes)
    if not routes or _route(projection) not in routes:
        raise ValidationError("PERMISSION_DENIED", "projection")
    grants = {}
    for grant in policy.body["grants"]:
        key = _route(grant)
        if key in grants:
            raise ValidationError("PERMISSION_DENIED", "grants")
        grants[key] = grant
    for route in routes:
        grant = grants.get(route)
        if grant is None or route[1] != "ANALYSIS":
            raise ValidationError("PERMISSION_DENIED", "grants")
        if sorted(ANALYSIS_FIELDS.intersection(grant["allowedFieldPaths"])) != paths:
            raise ValidationError("PERMISSION_DENIED", "grants.allowedFieldPaths")
    _check_withheld(body, allowed)
    descriptors = body["detailArtifacts"]
    expected = {item["partIndex"]: item["artifact"]["digest"] for item in descriptors}
    if len(details) != body["delivery"]["expectedPartCount"] or len(expected) != len(details):
        raise ValidationError("SOURCE_INCOMPLETE", "detailArtifacts")
    checked_parts = set()
    for detail in details:
        part = detail.body
        if detail.schema_id != DETAIL_ID or part["projection"] != projection:
            raise ValidationError("DATA_INVALID", "projection")
        index = part["partIndex"]
        if index in checked_parts or expected.get(index) != detail.digest:
            raise ValidationError("DATA_INVALID", "detailArtifacts")
        checked_parts.add(index)
        _check_withheld(part, allowed)
    # 자유 서술과 참조의 분류 결과는 검사한 전체 문서에 결합한다.
    if not {analysis.digest, *(detail.digest for detail in details)} <= cleared_content_digests:
        raise ValidationError("PERMISSION_DENIED", "projection")
