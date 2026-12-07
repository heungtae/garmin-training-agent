"""GTA-NUMERIC-1의 수치와 신뢰된 시간대 자료를 사용하는 기간 검사."""

from dataclasses import dataclass
from datetime import date, datetime, time, timezone
from fractions import Fraction
import re
from zoneinfo import ZoneInfo

from .documents import ValidationError


NUMERIC_STATES = {"observed", "computed", "estimated"}
ABSENT_STATES = ("withheld", "missing", "not_collected", "not_applicable")
FORMULAS = {"speed": ("distance(m) / duration(s)", "m/s"),
            "pace": ("duration(s) * 1000 / distance(m)", "s/km")}


def quantity_value(quantity, unit):
    if quantity["unit"] != unit:
        raise ValidationError("DATA_INVALID", "quantity.unit")
    wire = quantity["value"]
    if not re.fullmatch(r"(?:0|[1-9][0-9]{0,29})(?:\.[0-9]{1,18})?", wire):
        raise ValidationError("DATA_INVALID", "quantity.value")
    return Fraction(wire)


def bounded_fraction(value):
    limit = 10**256
    if abs(value.numerator) >= limit or value.denominator >= limit:
        raise ValidationError("RESOURCE_LIMIT", "quantity.value")
    return value


def _apply(operation, first, second):
    return bounded_fraction(operation(bounded_fraction(first), bounded_fraction(second)))


def _wire(scaled, places):
    whole, fraction = divmod(scaled, 10**places)
    if whole >= 10**30:
        raise ValidationError("DATA_INVALID", "quantity.value")
    return f"{whole}.{fraction:0{places}d}".rstrip("0").rstrip(".")


def exact_sum(quantities, unit):
    total = sum((quantity_value(quantity, unit) * 10**18 for quantity in quantities), Fraction())
    return _wire(total.numerator, 18)


def derived_wire(kind, distance, duration):
    if kind not in FORMULAS:
        raise ValidationError("DATA_INVALID", "calculationBasis")
    meters = quantity_value(distance, "m")
    seconds = quantity_value(duration, "s")
    numerator, denominator = (meters, seconds) if kind == "speed" else (
        _apply(Fraction.__mul__, seconds, Fraction(1000)), meters
    )
    if not denominator:
        return None
    exact = _apply(Fraction.__truediv__, numerator, denominator)
    scaled = _apply(Fraction.__mul__, exact, Fraction(10**6))
    quotient, remainder = divmod(scaled.numerator, scaled.denominator)
    twice_remainder = 2 * remainder
    if twice_remainder > scaled.denominator or (twice_remainder == scaled.denominator and quotient % 2):
        quotient += 1
    if exact and not quotient:
        raise ValidationError("DATA_INVALID", "quantity.value")
    return _wire(quotient, 6)


def check_metric(metric, units):
    state = metric["state"]
    quantity, source, basis = (metric[key] for key in ("quantity", "sourceRef", "calculationBasis"))
    if state in ABSENT_STATES:
        if quantity is not None or basis is not None or (state == "withheld" and source is not None):
            raise ValidationError("DATA_INVALID", "metrics")
        return
    if state not in NUMERIC_STATES or quantity is None or quantity["unit"] not in units:
        raise ValidationError("DATA_INVALID", "quantity")
    quantity_value(quantity, quantity["unit"])
    if (state == "observed" and not source) or (state in {"estimated", "computed"} and not basis):
        raise ValidationError("DATA_INVALID", "calculationBasis")


def check_basis(basis, formula, references, units, mode):
    segments = [segment.strip() for segment in basis.split(";")]
    source_fields = {segment.removeprefix("source=") for segment in segments if segment.startswith("source=")}
    source_fields = {reference.strip() for field in source_fields for reference in field.split(",")}
    unit_fields = [segment.partition("=")[2] for segment in segments
                   if segment.startswith(("inputUnit=", "inputs="))]
    if ("GTA-NUMERIC-1" not in segments or formula not in segments or mode not in segments
            or not references or source_fields != set(references)
            or any(not any(re.search(rf"(?<!\S){re.escape(unit)}(?=\s|,|$)", field)
                           for field in unit_fields) for unit in units)):
        raise ValidationError("DATA_INVALID", "calculationBasis")


def check_derived(kind, metric, distance, duration, references):
    formula, unit = FORMULAS[kind]
    check_metric(metric, {unit})
    if metric["state"] == "withheld":
        return
    missing = [item["state"] for item in (distance, duration) if item["state"] in ABSENT_STATES]
    if missing:
        expected = next(state for state in ABSENT_STATES if state in missing)
        if metric["state"] != expected:
            raise ValidationError("DATA_INVALID", "metrics")
        return
    value = derived_wire(kind, distance["quantity"], duration["quantity"])
    if value is None:
        if metric["state"] != "not_applicable":
            raise ValidationError("DATA_INVALID", "metrics")
    elif metric["state"] in {"computed", "estimated"}:
        check_basis(metric["calculationBasis"], formula, references, {"m", "s"},
                    "final6dp=ROUND_HALF_EVEN")
        if metric["quantity"]["value"] != value:
            raise ValidationError("DATA_INVALID", "quantity.value")


@dataclass(frozen=True)
class QualifiedZone:
    version: str
    zone: ZoneInfo


def qualified_zone(zones, key, version=None):
    entry = (zones or {}).get(key)
    if (not isinstance(entry, QualifiedZone) or not entry.version or entry.zone.key != key
            or (version is not None and version != entry.version)):
        raise ValidationError("DEPENDENCY_UNQUALIFIED", "timezone")
    return entry.zone


def period_bounds(period, zones):
    zone = qualified_zone(zones, period["timezone"])
    start = date.fromisoformat(period["startInclusive"])
    end = date.fromisoformat(period["endExclusive"])
    if start >= end:
        raise ValidationError("DATA_INVALID", "period")
    return start, end, zone


def _parse_timestamp(timestamp, field_path):
    if not re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}[Tt][0-9]{2}:[0-9]{2}:[0-9]{2}"
                        r"(?:\.[0-9]+)?(?:[Zz]|[+-](?:[01][0-9]|2[0-3]):[0-5][0-9])", timestamp):
        raise ValidationError("DATA_INVALID", field_path)
    try:
        return datetime.fromisoformat(timestamp.upper())
    except ValueError:
        raise ValidationError("DATA_INVALID", field_path) from None


def activity_in_period(timestamp, period, zones):
    start, end, zone = period_bounds(period, zones)
    parsed = _parse_timestamp(timestamp, "startedAt")
    try:
        instant = parsed.astimezone(timezone.utc)
        local = instant.astimezone(zone)
    except (OverflowError, ValueError):
        raise ValidationError("DATA_INVALID", "startedAt") from None
    if timestamp.endswith("-00:00"):
        raise ValidationError("DATA_INVALID", "startedAt")
    if parsed.utcoffset() != local.utcoffset() or not start <= local.date() < end:
        raise ValidationError("DATA_INVALID", "startedAt")
    return instant


def timestamp_order(timestamp, instant=None):
    if instant is None:
        instant = _parse_timestamp(timestamp, "observedAt").astimezone(timezone.utc)
    # RFC 3339의 소수 자릿수를 datetime의 마이크로초 정밀도로 자르지 않는다.
    match = re.search(r"\.([0-9]+)", timestamp)
    fraction = match[1].rstrip("0") if match else ""
    return instant.replace(microsecond=0), fraction


def plan_local_time(day, local_time, zone):
    local = datetime.combine(date.fromisoformat(day), time.fromisoformat(local_time))
    instants = set()
    for fold in (0, 1):
        try:
            instant = local.replace(tzinfo=zone, fold=fold).astimezone(timezone.utc)
            round_trip = instant.astimezone(zone).replace(tzinfo=None)
        except (ValueError, OverflowError):
            raise ValidationError("DATA_INVALID", "sessions.localTime") from None
        if round_trip == local:
            instants.add(instant)
    if len(instants) != 1:
        raise ValidationError("DATA_INVALID", "sessions.localTime")
    return instants.pop()
