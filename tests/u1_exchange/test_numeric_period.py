from datetime import timezone
from fractions import Fraction
import unittest
from zoneinfo import ZoneInfo

from src.u1_exchange.documents import ValidationError
from src.u1_exchange.numeric_period import (
    QualifiedZone, activity_in_period, bounded_fraction, check_derived, check_metric,
    derived_wire, exact_sum, plan_local_time, qualified_zone, quantity_value, timestamp_order,
)


def quantity(value, unit):
    return {"value": value, "unit": unit}


def metric(value, unit, state="observed", basis=None):
    return {"state": state, "quantity": quantity(value, unit) if value is not None else None,
            "sourceRef": "synthetic" if state == "observed" else None, "calculationBasis": basis}


class NumericPeriodTests(unittest.TestCase):
    def test_NUM_01_to_07_10_to_13_and_16(self):
        largest = "9" * 30
        cases = (
            (1, "speed", "1", "3", "0.333333"),
            (2, "pace", "3", "1", "333.333333"),
            (3, "speed", "1", "128", "0.007812"),
            (4, "speed", "3", "128", "0.023438"),
            (5, "speed", "0", "3", "0"),
            (6, "speed", "1", "0", None),
            (7, "pace", "0", "1", None),
            (10, "speed", largest, "1", largest),
            (11, "speed", "1" + "0" * 30, "1", "DATA_INVALID"),
            (12, "speed", "0.000001", "1", "0.000001"),
            (13, "speed", "0.0000001", "1", "DATA_INVALID"),
            (16, "pace", "1", "128", "128000"),
        )
        for identifier, kind, distance, duration, expected in cases:
            with self.subTest(case=identifier):
                inputs = (kind, quantity(distance, "m"), quantity(duration, "s"))
                if expected == "DATA_INVALID":
                    with self.assertRaisesRegex(ValidationError, expected):
                        derived_wire(*inputs)
                else:
                    self.assertEqual(derived_wire(*inputs), expected)

    def test_NUM_08_14_15_and_unit_mixing(self):
        self.assertEqual(exact_sum([quantity("0.1", "m"), quantity("0.2", "m")], "m"), "0.3")
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            exact_sum([quantity("9" * 30, "m"), quantity("1", "m")], "m")
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            exact_sum([quantity("1", "m"), quantity("1", "s")], "m")
        self.assertEqual(exact_sum([quantity("0.000000000000000001", "s")] * 2, "s"),
                         "0.000000000000000002")

    def test_NUM_09_exact_comparison_and_required_basis(self):
        basis = ("GTA-NUMERIC-1; distance(m) / duration(s); source=synthetic@v1; "
                 "inputs=1 m, 3 s; final6dp=ROUND_HALF_EVEN")
        inputs = (metric("1", "m"), metric("3", "s"), ["synthetic@v1"])
        check_derived("speed", metric("0.333333", "m/s", "computed", basis), *inputs)
        for wire, evidence in (("0.333333333", basis), ("0.3333330", basis),
                               ("0.333333", None), ("0.333333", basis.replace("@v1", "@wrong"))):
            with self.subTest(wire=wire), self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                check_derived("speed", metric(wire, "m/s", "computed", evidence), *inputs)

    def test_profile_digit_boundaries(self):
        self.assertEqual(quantity_value(quantity("0." + "0" * 17 + "1", "m"), "m"),
                         Fraction(1, 10**18))
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            quantity_value(quantity("0." + "0" * 18 + "1", "m"), "m")
        for value in (Fraction(10**255), Fraction(1, 10**255)):
            self.assertEqual(bounded_fraction(value), value)
        for value in (Fraction(10**256), Fraction(1, 10**256)):
            with self.assertRaisesRegex(ValidationError, "RESOURCE_LIMIT"):
                bounded_fraction(value)

    def test_states_distinguish_zero_absence_and_estimates(self):
        check_metric(metric("0", "m"), {"m"})
        for state in ("missing", "not_collected", "not_applicable", "withheld"):
            check_metric(metric(None, "m", state), {"m"})
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            check_metric(metric("0", "m", "estimated"), {"m"})

    def test_period_includes_start_excludes_end_and_validates_offset(self):
        zone = ZoneInfo("Asia/Seoul")
        zones = {zone.key: QualifiedZone("synthetic-tzdb", zone)}
        period = {"startInclusive": "2024-02-29", "endExclusive": "2024-03-01", "timezone": zone.key}
        start = "2024-02-29T00:00:00+09:00"
        self.assertEqual(activity_in_period(start, period, zones).isoformat(), "2024-02-28T15:00:00+00:00")
        for stamp in ("2024-03-01T00:00:00+09:00", "2024-02-29T00:00:00+08:00"):
            with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                activity_in_period(stamp, period, zones)
        with self.assertRaisesRegex(ValidationError, "DEPENDENCY_UNQUALIFIED"):
            qualified_zone(zones, zone.key, "different")

    def test_dst_nonexistent_ambiguous_and_unique_local_times(self):
        zone = ZoneInfo("America/New_York")
        for day, clock in (("2024-03-10", "02:30"), ("2024-11-03", "01:30")):
            with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                plan_local_time(day, clock, zone)
        self.assertEqual(plan_local_time("2024-11-03", "02:30", zone).tzinfo, timezone.utc)
        period = {"startInclusive": "2024-11-03", "endExclusive": "2024-11-04", "timezone": zone.key}
        zones = {zone.key: QualifiedZone("synthetic-tzdb", zone)}
        self.assertNotEqual(activity_in_period("2024-11-03T01:30:00-04:00", period, zones),
                            activity_in_period("2024-11-03T01:30:00-05:00", period, zones))

    def test_rfc3339_utc_case_and_invalid_timestamp_boundary(self):
        zone = ZoneInfo("UTC")
        zones = {zone.key: QualifiedZone("synthetic-tzdb", zone)}
        period = {"startInclusive": "2026-11-16", "endExclusive": "2026-11-17", "timezone": zone.key}
        upper, lower = "2026-11-16T00:00:00.0000001Z", "2026-11-16t00:00:00.0000001z"
        self.assertEqual(activity_in_period(upper, period, zones), activity_in_period(lower, period, zones))
        self.assertEqual(timestamp_order(upper), timestamp_order(lower))
        for invalid in ("2026-11-17T00:00:00z", "2026-11-16T99:00:00Z", "2026-11-16T07:00:00+00:99"):
            with self.subTest(stamp=invalid), self.assertRaisesRegex(ValidationError, "DATA_INVALID.*startedAt"):
                activity_in_period(invalid, period, zones)
