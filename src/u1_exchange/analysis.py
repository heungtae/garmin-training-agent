"""C03 manifest, 상세 조각, 원천 수집 상태와 요약의 의미 대조."""

from collections import defaultdict
from dataclasses import dataclass

from .documents import DETAIL_ID, SCHEMA_PREFIX, ValidationError, validate_document
from .numeric_period import (
    ABSENT_STATES, activity_in_period, check_basis, check_derived, check_metric,
    exact_sum, period_bounds, timestamp_order,
)


ANALYSIS_ID = f"{SCHEMA_PREFIX}C03:1.0.0"
LINEAGE = ("snapshotId", "sourceSnapshotRef", "subjectRef", "projection")
UNITS = {"distance": {"m"}, "duration": {"s"}, "pace": {"s/km"},
         "speed": {"m/s"}, "heartRate": {"bpm"}}


@dataclass(frozen=True)
class DetailRead:
    version_ref: str | None
    raw: bytes | None


@dataclass(frozen=True)
class AnalysisResult:
    source_completeness: str
    effective_completeness: str
    failed_part_ranges: tuple[tuple[int, int], ...]
    summary_verified: bool
    code: str | None = None


def _inside(inner, outer, zones):
    start, end, _ = period_bounds(inner, zones)
    outer_start, outer_end, _ = period_bounds(outer, zones)
    if inner["timezone"] != outer["timezone"] or start < outer_start or end > outer_end:
        raise ValidationError("DATA_INVALID", "period")


def _source_state(root, zones):
    state = root["completeness"]
    missing = root["missingPeriods"]
    collected = root["sourceCollectedAt"] is not None
    count = root["delivery"]["expectedActivityCount"]
    for period in missing:
        _inside(period, root["period"], zones)
    if state == "COMPLETE":
        valid = collected and not missing and count > 0
    elif state == "PARTIAL":
        valid = collected and bool(missing)
    elif state == "EMPTY":
        valid = collected and not missing and count == 0 and not root["summaryBySport"]
    else:
        valid = not collected and missing == [root["period"]] and count == 0 and not root["summaryBySport"]
    if not valid:
        raise ValidationError("DATA_INVALID", "completeness")


def _detail_activities(root, reads, zones, limits):
    delivery = root["delivery"]
    part_count = delivery["expectedPartCount"]
    descriptors = root["detailArtifacts"]
    indices = [item["partIndex"] for item in descriptors]
    keys = [tuple(item["artifact"][field] for field in ("storeAlias", "objectId", "versionRef"))
            for item in descriptors]
    expected = delivery["expectedActivityCount"]
    declared = sum(item["activityCount"] for item in descriptors)
    missing_count = part_count - len(descriptors)
    if (indices != sorted(set(indices)) or any(index >= part_count for index in indices)
            or len(keys) != len(set(keys)) or declared + missing_count > expected
            or (not missing_count and declared != expected)):
        raise ValidationError("DATA_INVALID", "detailArtifacts")
    activities, failures = [], []
    cursor = 0
    for descriptor, key in zip(descriptors, keys, strict=True):
        index = descriptor["partIndex"]
        period = descriptor["period"]
        _inside(period, root["period"], zones)
        if cursor < index:
            failures.append((cursor, index))
        cursor = index + 1
        read = reads.get(key)
        if read is None or read.raw is None or read.version_ref != key[2]:
            failures.append((index, index + 1))
            continue
        detail = validate_document(read.raw, DETAIL_ID, limits)
        if detail.digest != descriptor["artifact"]["digest"]:
            failures.append((index, index + 1))
            continue
        body = detail.body
        if (any(body[field] != root[field] for field in LINEAGE)
                or body["rootPeriod"] != root["period"] or body["period"] != period
                or body["partIndex"] != index or body["partCount"] != part_count
                or len(body["activities"]) != descriptor["activityCount"]):
            raise ValidationError("DATA_INVALID", "detailArtifacts")
        activities.extend((activity, period) for activity in body["activities"])
    if cursor < part_count:
        failures.append((cursor, part_count))
    return activities, tuple(failures)


def _activity_groups(activities, zones):
    groups = defaultdict(list)
    seen = set()
    previous = None
    for activity, period in activities:
        identifier = activity["activityId"]
        started = activity["startedAt"]
        order = (timestamp_order(started, activity_in_period(started, period, zones)), identifier)
        if identifier in seen or (previous is not None and order < previous):
            raise ValidationError("DATA_INVALID", "activities")
        previous = order
        seen.add(identifier)
        metrics = activity["metrics"]
        for name, units in UNITS.items():
            metric = metrics[name]
            check_metric(metric, units)
            if name not in {"pace", "speed"} and metric["state"] == "computed":
                # 활동 원천 지표에 대한 승인된 재계산식은 이 교환 프로필에 없다.
                raise ValidationError("DEPENDENCY_UNQUALIFIED", "activities.metrics." + name)
        references = {f'{identifier}@{activity["sourceRevision"]}'}
        for kind in ("pace", "speed"):
            check_derived(kind, metrics[kind], metrics["distance"], metrics["duration"], references)
        groups[activity["sport"]].append(activity)
    return groups


def _check_summary(root, groups):
    rows = root["summaryBySport"]
    if "summary.totals" not in root["projection"]["allowedFieldPaths"]:
        if rows:
            raise ValidationError("PERMISSION_DENIED", "summaryBySport")
        return
    if len(rows) != len(groups) or {row["sport"] for row in rows} != groups.keys():
        raise ValidationError("DATA_INVALID", "summaryBySport")
    for row in rows:
        activities = groups[row["sport"]]
        if row["activityCount"] != len(activities):
            raise ValidationError("DATA_INVALID", "summaryBySport.activityCount")
        for name in ("distance", "duration"):
            unit = next(iter(UNITS[name]))
            metric = row[name]
            check_metric(metric, {unit})
            source = [activity["metrics"][name] for activity in activities]
            states = {item["state"] for item in source}
            numeric = [item["quantity"] for item in source if item["quantity"] is not None]
            if "withheld" in states or "activity." + name not in root["projection"]["allowedFieldPaths"]:
                expected = "withheld"
            else:
                expected = next((state for state in ABSENT_STATES[1:3] if state in states), None)
                if expected is None:
                    expected = "not_applicable" if not numeric else "estimated" if "estimated" in states else "computed"
            if metric["state"] != expected:
                raise ValidationError("DATA_INVALID", "summaryBySport")
            if expected in {"computed", "estimated"}:
                if metric["quantity"]["value"] != exact_sum(numeric, unit):
                    raise ValidationError("DATA_INVALID", "summaryBySport")
                refs = {f'{item["activityId"]}@{item["sourceRevision"]}' for item in activities
                        if item["metrics"][name]["quantity"] is not None}
                check_basis(metric["calculationBasis"], f"sum({name})", refs, {unit}, "exact-sum")


def validate_analysis(document, reads, zones, limits):
    if document.schema_id != ANALYSIS_ID:
        raise ValidationError("DATA_INVALID", "documentType")
    root = document.body
    period_bounds(root["period"], zones)
    _source_state(root, zones)
    declared = root["completeness"]
    if root["delivery"]["mode"] == "INLINE":
        if len(root["activities"]) != root["delivery"]["expectedActivityCount"]:
            raise ValidationError("DATA_INVALID", "delivery.expectedActivityCount")
        activities = [(item, root["period"]) for item in root["activities"]]
        failures = ()
    else:
        activities, failures = _detail_activities(root, reads, zones, limits)
    groups = _activity_groups(activities, zones)
    if failures:
        return AnalysisResult(declared, "PARTIAL", failures, False, "SOURCE_INCOMPLETE")
    _check_summary(root, groups)
    return AnalysisResult(declared, declared, (), True, "SOURCE_INCOMPLETE" if declared == "PARTIAL" else None)
