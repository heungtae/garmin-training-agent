"""C05~C08의 로컬 의미·계보·결과 표현 검사."""

from collections import defaultdict
from collections.abc import Mapping
from dataclasses import dataclass
from datetime import date

from .documents import SCHEMA_PREFIX, ValidationError
from .numeric_period import period_bounds, plan_local_time, qualified_zone, quantity_value, timestamp_order


WEEKDAYS = ("MO", "TU", "WE", "TH", "FR", "SA", "SU")
INTENSITY_UNITS = {"heart_rate": "bpm", "pace": "s/km", "speed": "m/s", "rpe": "rpe"}
DISPOSITION_ACTIONS = {"REPLACE": "REPLACE_PLAN", "WITHDRAW": "WITHDRAW_PLAN",
                       "CANCEL_PUBLICATION": "CANCEL_PUBLICATION"}


def _body(document, contract):
    if document.schema_id != f"{SCHEMA_PREFIX}{contract}:1.0.0":
        raise ValidationError("DATA_INVALID", "schemaVersion")
    return document.body


def _distinct(items, fields):
    for field in fields:
        if len({item[field] for item in items}) != len(items):
            raise ValidationError("DATA_INVALID", field)


def _intensity(intensity, qualified_scales):
    kind = intensity["basis"]
    lower, upper, scale = (intensity[key] for key in ("lower", "upper", "scaleRef"))
    if kind == "qualitative":
        if any(item is not None for item in (lower, upper, scale)):
            raise ValidationError("DATA_INVALID", "sessions.intensity")
        return
    values = [quantity_value(quantity, INTENSITY_UNITS[kind])
              for quantity in (lower, upper) if quantity is not None]
    if not values or values != sorted(values) or (kind != "rpe" and scale is not None):
        raise ValidationError("DATA_INVALID", "sessions.intensity")
    if kind == "rpe" and (scale is None or scale not in qualified_scales):
        raise ValidationError("DEPENDENCY_UNQUALIFIED", "sessions.intensity.scaleRef")


def _minute(clock):
    hour, minute = map(int, clock.split(":"))
    return hour * 60 + minute


def _availability(goal):
    windows = defaultdict(list)
    for item in goal["availability"]:
        first, last = _minute(item["from"]), _minute(item["to"])
        if first >= last:
            raise ValidationError("DATA_INVALID", "goal.availability")
        windows[item["weekday"]].append((first, last))
    for fixed in goal["fixedActivities"]:
        day = date.fromisoformat(fixed["date"]) if fixed["date"] is not None else None
        weekday = fixed["weekday"]
        first, last = fixed["from"], fixed["to"]
        if ((day is None and weekday is None)
                or (day is not None and weekday is not None and WEEKDAYS[day.weekday()] != weekday)
                or ((first is None) != (last is None))
                or (first is not None and first >= last)):
            raise ValidationError("DATA_INVALID", "goal.fixedActivities")
    return windows


def _check_slot(session, clock, duration, windows, fixed):
    day = date.fromisoformat(session["date"])
    weekday = WEEKDAYS[day.weekday()]
    begins = _minute(clock)
    ends = begins + duration / 60
    if not any(start <= begins and ends <= end for start, end in windows[weekday]):
        raise ValidationError("DATA_INVALID", "sessions.localTime")
    for activity in fixed:
        applies = (activity["date"] == session["date"] if activity["date"] is not None
                   else activity["weekday"] == weekday)
        if applies and (activity["from"] is None
                        or begins < _minute(activity["to"]) and _minute(activity["from"]) < ends):
            raise ValidationError("DATA_INVALID", "goal.fixedActivities")
    return begins, ends


def validate_plan(plan, policy, zones, *, qualified_scales=frozenset()):
    body = _body(plan, "C05")
    current = _body(policy, "C04")
    timing = body["timingPolicy"]
    if (current["subjectRef"] != body["subjectRef"] or body["policyDigest"] != policy.digest
            or timing != current["timingPolicy"] or timing["policyId"] != current["policyId"]
            or timing["policyRevision"] != current["policyRevision"]):
        raise ValidationError("CONTENT_MISMATCH", "policyDigest")
    if current["state"] != "ACTIVE":
        raise ValidationError("PERMISSION_DENIED", "policyDigest")
    if body["period"]["timezone"] != timing["timezone"]:
        raise ValidationError("DATA_INVALID", "timingPolicy.timezone")
    start, end, _ = period_bounds(body["period"], zones)
    zone = qualified_zone(zones, timing["timezone"], timing["tzdbVersion"])
    goal = body["goal"]
    target = date.fromisoformat(goal["targetDate"])
    if not start <= target < end or end.toordinal() != target.toordinal() + 1:
        raise ValidationError("DATA_INVALID", "goal.targetDate")
    for name, unit in (("targetDistance", "m"), ("targetTime", "s")):
        if goal[name] is not None:
            quantity_value(goal[name], unit)
    weeks = [date.fromisoformat(item["weekStart"]) for item in body["weeklyObjectives"]]
    expected_weeks = range(start.toordinal() - start.weekday(), end.toordinal(), 7)
    if sorted(item.toordinal() for item in weeks) != list(expected_weeks):
        raise ValidationError("DATA_INVALID", "weeklyObjectives")
    if (body["previousPlanDigest"] is None) != (body["changeReason"] is None):
        raise ValidationError("DATA_INVALID", "changeReason")
    windows = _availability(goal)
    rests = {date.fromisoformat(day) for day in body["restDates"]}
    _distinct(body["sessions"], ("sessionId", "sessionVersionId"))
    days = defaultdict(list)
    instants = {}
    for session in body["sessions"]:
        day = date.fromisoformat(session["date"])
        duration = quantity_value(session["expectedDuration"], "s")
        if not duration or day in rests or not start <= day < end:
            raise ValidationError("DATA_INVALID", "sessions")
        distance = session["expectedDistance"]
        if distance is not None:
            quantity_value(distance, "m")
        _intensity(session["intensity"], qualified_scales)
        clock = session["localTime"] or timing["defaultLocalTime"]
        first, last = _check_slot(session, clock, duration, windows, goal["fixedActivities"])
        days[day].append((first, last))
        instants[session["sessionId"]] = plan_local_time(session["date"], clock, zone)
    if any(not start <= day < end for day in rests) or len(days.keys() | rests) != (end - start).days:
        raise ValidationError("DATA_INVALID", "restDates")
    for slots in days.values():
        slots.sort()
        if any(first[1] > second[0] for first, second in zip(slots, slots[1:])):
            raise ValidationError("DATA_INVALID", "sessions.localTime")
    return instants


@dataclass(frozen=True)
class RevisionResult:
    code: str | None
    last_valid: object
    changed_sessions: frozenset[str] = frozenset()


def _session_map(plan):
    return {session["sessionId"]: session for session in plan.body["sessions"]}


def _session_timing(session, timing):
    return (session["date"], session["localTime"] or timing["defaultLocalTime"],
            timing["timezone"], timing["tzdbVersion"], timing["calendarAlias"])


def _effective_timing(timing, zones):
    day, clock, timezone, version, calendar = timing
    return calendar, plan_local_time(day, clock, qualified_zone(zones, timezone, version))


def _modified_sessions(old, new, old_timing, new_timing, zones):
    modified = set()
    for key in old.keys() & new.keys():
        old_data = {name: value for name, value in old[key].items() if name != "sessionVersionId"}
        new_data = {name: value for name, value in new[key].items() if name != "sessionVersionId"}
        before = _session_timing(old[key], old_timing)
        after = _session_timing(new[key], new_timing)
        changed = old_data != new_data or (
            before != after and _effective_timing(before, zones) != _effective_timing(after, zones)
        )
        if changed != (old[key]["sessionVersionId"] != new[key]["sessionVersionId"]):
            raise ValidationError("CONTENT_MISMATCH", "sessions.sessionVersionId")
        if changed:
            modified.add(key)
    return modified


def check_revision(candidate, latest, known_versions, sibling_versions, before, after, *, zones=None):
    body = _body(candidate, "C05")
    if not before or before != after:
        return RevisionResult("REMOTE_CONFLICT", latest)
    if before[-1] != candidate.digest:
        return RevisionResult("CONTENT_MISMATCH", latest)
    version = body["versionId"]
    known_digest = known_versions.get(version)
    if known_digest is not None and known_digest != candidate.digest:
        return RevisionResult("CONTENT_MISMATCH", latest)
    if latest is None:
        return RevisionResult("REMOTE_CONFLICT", latest)
    if latest.digest == candidate.digest:
        return RevisionResult(None, latest)
    previous = _body(latest, "C05")
    if (any(body[key] != previous[key] for key in ("subjectRef", "planId"))
            or version == previous["versionId"] or known_digest is not None
            or body["previousPlanDigest"] != latest.digest or not body["changeReason"]
            or any(sibling != version for sibling in sibling_versions)):
        return RevisionResult("REMOTE_CONFLICT", latest)
    old, new = _session_map(latest), _session_map(candidate)
    try:
        modified = _modified_sessions(old, new, previous["timingPolicy"], body["timingPolicy"], zones)
    except ValidationError as error:
        return RevisionResult(error.code, latest)
    changed = (old.keys() ^ new.keys()) | modified
    return RevisionResult(None, latest, frozenset(changed))


def _declaration_binding(target, declaration, artifact, policy_digest, kind, action):
    claim = _body(declaration, "C06")
    body = target.body
    if (claim["documentKind"] != kind or claim["authorizedActions"] != [action]
            or claim["claimedSubjectRef"] != body["subjectRef"]):
        raise ValidationError("DATA_INVALID", "authorizedActions")
    if (claim["targetDigest"] != target.digest or artifact["digest"] != target.digest
            or claim["evidenceLocator"]["sourceArtifact"] != artifact
            or claim["policyDigest"] != policy_digest or body["policyDigest"] != policy_digest):
        raise ValidationError("CONTENT_MISMATCH", "targetDigest")


def validate_plan_declaration(plan, declaration, artifact, policy):
    body = _body(plan, "C05")
    current = _body(policy, "C04")
    if current["subjectRef"] != body["subjectRef"] or current["state"] != "ACTIVE":
        raise ValidationError("POLICY_UNVERIFIED", "policyDigest")
    _declaration_binding(plan, declaration, artifact, policy.digest, "PLAN", "PUBLISH_PLAN")
    return "APPROVAL_PROFILE_UNQUALIFIED"


@dataclass(frozen=True)
class DispositionImpact:
    request_digest: str
    session_ids: frozenset[str]


def validate_disposition_impact(request, declaration, artifact, current, policy, *,
                                future_managed_ids, replacement=None, zones=None,
                                qualified_scales=frozenset(), approved_added_session_ids=frozenset()):
    """추가 세션의 게시 범위와 기존 미래 세션의 처분 범위를 대조한다."""
    body = _body(request, "C07")
    plan = _body(current, "C05")
    current_policy = _body(policy, "C04")
    if current_policy["subjectRef"] != plan["subjectRef"] or current_policy["state"] != "ACTIVE":
        raise ValidationError("POLICY_UNVERIFIED", "policyDigest")
    if any(body[key] != plan[key] for key in ("subjectRef", "planId")):
        raise ValidationError("DATA_INVALID", "planId")
    if body["expectedVersionId"] != plan["versionId"] or body["expectedPlanDigest"] != current.digest:
        raise ValidationError("REMOTE_CONFLICT", "expectedVersionId")
    _declaration_binding(request, declaration, artifact, policy.digest, "DISPOSITION",
                         DISPOSITION_ACTIONS[body["action"]])
    impact = body["impact"]
    sessions = _session_map(current)
    eligible = frozenset(future_managed_ids) & sessions.keys()
    explicit_scope = impact["scope"] == "SELECTED_FUTURE"
    selected = frozenset(impact["sessionIds"]) if explicit_scope else eligible
    if not selected <= eligible:
        raise ValidationError("DATA_INVALID", "impact.sessionIds")
    if body["action"] == "REPLACE":
        if replacement is None:
            raise ValidationError("APPROVAL_UNVERIFIED", "replacementPlan")
        new_plan, new_declaration = replacement
        new = _body(new_plan, "C05")
        if (new["planId"] != plan["planId"] or new["subjectRef"] != plan["subjectRef"]
                or new["versionId"] == plan["versionId"] or new["previousPlanDigest"] != current.digest):
            raise ValidationError("REMOTE_CONFLICT", "replacementPlan")
        validate_plan(new_plan, policy, zones, qualified_scales=qualified_scales)
        validate_plan_declaration(new_plan, new_declaration, body["replacementPlan"], policy)
        replacements = _session_map(new_plan)
        modified = _modified_sessions(sessions, replacements, plan["timingPolicy"], new["timingPolicy"], zones)
        added = replacements.keys() - sessions.keys()
        affected = (sessions.keys() - replacements.keys()) | modified
        if not affected <= selected or (explicit_scope and affected != selected):
            raise ValidationError("DATA_INVALID", "impact.sessionIds")
        if added != approved_added_session_ids:
            raise ValidationError("APPROVAL_UNVERIFIED", "replacementPlan")
        selected = affected
    return DispositionImpact(request.digest, frozenset(selected))


def validate_disposition(request, declaration, artifact, current, policy, **context):
    impact = validate_disposition_impact(request, declaration, artifact, current, policy, **context)
    return impact.session_ids, "APPROVAL_PROFILE_UNQUALIFIED"


@dataclass(frozen=True)
class PublicationScope:
    plan_digest: str
    work_id: str
    session_ids: frozenset[str]


@dataclass(frozen=True)
class ResultEvidence:
    subject_ref: str
    work_id: str
    stage: str
    producer: str
    target_digest: str
    target_version: str
    session_ids: frozenset[str] = frozenset()
    confirmed_session_ids: frozenset[str] = frozenset()
    confirmed: bool = False
    confirmed_remote_references: Mapping[str, str] | None = None


def _check_publication_scope(scope, plan_digest, work_id, actual, reported):
    if scope is None:
        raise ValidationError("OUTCOME_UNKNOWN", "sessionResults")
    if scope.plan_digest != plan_digest:
        raise ValidationError("REMOTE_CONFLICT", "targetDigest")
    if scope.work_id != work_id:
        raise ValidationError("REMOTE_CONFLICT", "workId")
    if actual != scope.session_ids or reported != scope.session_ids:
        raise ValidationError("OUTCOME_UNKNOWN", "sessionResults")


def _check_calendar_references(results, references):
    for item in results:
        reference = item["remoteReference"]
        if item["state"] != "SUCCESS" and reference is None:
            continue
        confirmed = references.get(item["sessionId"])
        if confirmed is None or reference is None:
            raise ValidationError("OUTCOME_UNKNOWN", "sessionResults.remoteReference")
        if reference != confirmed:
            raise ValidationError("REMOTE_CONFLICT", "sessionResults.remoteReference")


def validate_receipt(receipt, target, evidence, current_version, *,
                     disposition_impact=None, publication_scope=None):
    """처분 결과에서는 current_version에 원 처분 대상 계획의 버전을 전달한다."""
    body = _body(receipt, "C08")
    target_body = target.body
    plan_target = target.schema_id == f"{SCHEMA_PREFIX}C05:1.0.0"
    disposition_target = target.schema_id == f"{SCHEMA_PREFIX}C07:1.0.0"
    calendar = body["stage"] == "CALENDAR"
    if calendar and not (plan_target or disposition_target):
        raise ValidationError("DATA_INVALID", "targetDigest")
    if plan_target and target_body["versionId"] != current_version:
        raise ValidationError("REMOTE_CONFLICT", "versionId")
    if disposition_target and target_body["expectedVersionId"] != current_version:
        raise ValidationError("REMOTE_CONFLICT", "expectedVersionId")
    if (evidence.target_version != current_version or evidence.target_digest != target.digest
            or body["targetDigest"] not in (None, target.digest)):
        raise ValidationError("REMOTE_CONFLICT", "targetDigest")
    if target_body.get("subjectRef") != evidence.subject_ref:
        raise ValidationError("DATA_INVALID", "subjectRef")
    if (body["subjectRef"], body["workId"], body["stage"], body["producerUnit"]) != (
            evidence.subject_ref, evidence.work_id, evidence.stage, evidence.producer):
        raise ValidationError("DATA_INVALID", "workId")
    success = body["state"] == "SUCCESS"
    last = body["lastSuccessfulAt"]
    if last is not None and timestamp_order(last) > timestamp_order(body["observedAt"]):
        raise ValidationError("DATA_INVALID", "lastSuccessfulAt")
    if success and (not evidence.confirmed or last is None or body["targetDigest"] is None):
        raise ValidationError("OUTCOME_UNKNOWN", "state")
    results = body["sessionResults"]
    _distinct(results, ("sessionId",))
    actual = {item["sessionId"] for item in results}
    if plan_target:
        target_ids = {session["sessionId"] for session in target_body["sessions"]}
        if not (actual | evidence.session_ids | evidence.confirmed_session_ids) <= target_ids:
            raise ValidationError("DATA_INVALID", "sessionResults")
    elif disposition_target:
        if disposition_impact is None:
            raise ValidationError("OUTCOME_UNKNOWN", "sessionResults")
        if disposition_impact.request_digest != target.digest:
            raise ValidationError("REMOTE_CONFLICT", "targetDigest")
        expected = disposition_impact.session_ids
        impact = target_body["impact"]
        if impact["scope"] == "SELECTED_FUTURE" and expected != set(impact["sessionIds"]):
            raise ValidationError("DATA_INVALID", "sessionResults")
        if (evidence.session_ids != expected or actual != expected
                or not evidence.confirmed_session_ids <= expected):
            raise ValidationError("DATA_INVALID", "sessionResults")
    if calendar:
        if plan_target:
            _check_publication_scope(publication_scope, target.digest, body["workId"], actual, evidence.session_ids)
        succeeded = {item["sessionId"] for item in results if item["state"] == "SUCCESS"}
        if actual != evidence.session_ids or not succeeded <= evidence.confirmed_session_ids:
            raise ValidationError("OUTCOME_UNKNOWN", "sessionResults")
        _check_calendar_references(results, evidence.confirmed_remote_references or {})
        mixed_success = bool(succeeded and succeeded != actual)
        if (success and (not actual or succeeded != actual)
                or (mixed_success != (body["state"] == "PARTIAL"))
                or (actual and succeeded == actual and not success)):
            raise ValidationError("DATA_INVALID", "state")
        if mixed_success and last is None:
            raise ValidationError("DATA_INVALID", "lastSuccessfulAt")
        if mixed_success and body["targetDigest"] is None:
            raise ValidationError("OUTCOME_UNKNOWN", "targetDigest")
    return body["state"]
