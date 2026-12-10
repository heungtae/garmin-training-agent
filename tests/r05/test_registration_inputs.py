"""승인된 R-05 입력 판정 규칙을 합성 관측으로 검증한다."""

import copy
import json
from pathlib import Path
import unittest


PURPOSES = {"COLLECTION_SYNC", "PLAN_CHECK"}
NON_IDENTIFIER_VALUES = PURPOSES | {"unobservable"}
SOURCES = ("installation", "intent", "revision", "units")
REQUIRED_UNIT_EXPECTATIONS = {
    "manager", "timer", "oneshot", "target", "timerBody", "oneshotBody",
    "timerOverride", "oneshotOverride", "registered", "active",
}


def data_strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for item in value.values():
            yield from data_strings(item)
    elif isinstance(value, list):
        for item in value:
            yield from data_strings(item)


def apply_changes(baseline, changes):
    scenario = copy.deepcopy(baseline)
    for path, value in changes.items():
        *parents, field = path.split(".")
        group = scenario
        for parent in parents:
            group = group[parent]
        if field not in group:
            raise ValueError(f"Unknown fixture field: {path}")
        group[field] = value
    return scenario


class SyntheticReader:
    """현재 시도에서 조회한 값과 이전 시도의 값을 구별한다."""

    def __init__(self, attempt, scenario, stale_group):
        self.attempt = attempt
        self.scenario = scenario
        self.stale_group = stale_group
        self.initial_reads = []

    def read(self, phase, source):
        if phase == "observed":
            self.initial_reads.append(source)
        origin = self.attempt
        if source == self.stale_group:
            origin = "fixture-first-attempt"
        return origin, self.scenario[phase][source]


def matches(observed, expected):
    return (
        isinstance(observed, dict)
        and all(value is not None and observed.get(key) == value
                for key, value in expected.items())
    )


def publication_decision(scenario, reader):
    """제품과 독립적인 테스트 전용 판정 모델."""
    initial = {source: reader.read("observed", source) for source in SOURCES}
    target = scenario["target"]
    unit_expectation = scenario["unitExpectation"]
    if not isinstance(unit_expectation, dict):
        return "hold"
    if not REQUIRED_UNIT_EXPECTATIONS.issubset(unit_expectation):
        return "hold"
    expected = {
        "installation": {"id": target["installation"]},
        "intent": {**target, "protected": True},
        "revision": {
            "configurationId": target["configurationId"],
            "configurationRevision": target["configurationRevision"],
            "committed": True,
        },
        "units": unit_expectation,
    }
    if target["jobPurpose"] not in PURPOSES:
        return "hold"
    for source, (attempt, value) in initial.items():
        if attempt != reader.attempt or not matches(value, expected[source]):
            return "hold"

    if scenario["interrupted"] or scenario["consistencyProven"] is not True:
        return "hold"
    final = {source: reader.read("final", source) for source in SOURCES}
    if final != initial:
        return "hold"
    return "eligible"


class RegistrationInputTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        fixture_path = Path(__file__).with_name("registration-input-cases.json")
        fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
        cls.baseline = fixture["baseline"]
        cls.cases = fixture["cases"]

    def test_registration_decisions(self):
        for case in self.cases:
            with self.subTest(scenario=case["id"], variant=case["name"]):
                scenario = apply_changes(self.baseline, case["changes"])
                attempt = "fixture-first-attempt"
                if case.get("retry"):
                    previous = apply_changes(self.baseline, {"interrupted": True})
                    first_reader = SyntheticReader(attempt, previous, None)
                    self.assertEqual(publication_decision(previous, first_reader), "hold")
                    attempt = "fixture-retry-attempt"

                reader = SyntheticReader(attempt, scenario, case.get("staleGroup"))
                actual = publication_decision(scenario, reader)
                self.assertEqual(actual, case["expected"])
                if "expectedReads" in case:
                    self.assertCountEqual(reader.initial_reads, case["expectedReads"])

    def test_evidence_coverage_and_boundary(self):
        self.assertEqual({case["id"] for case in self.cases}, {
            "V01", "V02", "V03", "V04", "V05", "V06", "V07", "V08", "V09",
        })
        evidence, = [case["evidence"] for case in self.cases if case["id"] == "V07"]
        self.assertEqual(evidence, {"kind": "synthetic", "actualIntegration": "unverified"})
        for case in self.cases:
            with self.subTest(scenario=case["id"], variant=case["name"]):
                scenario = apply_changes(self.baseline, case["changes"])
                for value in data_strings(scenario):
                    self.assertTrue(value.startswith("fixture-") or value in NON_IDENTIFIER_VALUES)

    def test_missing_unit_expectation_holds(self):
        for field in sorted(REQUIRED_UNIT_EXPECTATIONS):
            with self.subTest(field=field):
                scenario = copy.deepcopy(self.baseline)
                del scenario["unitExpectation"][field]
                original_value = scenario["observed"]["units"][field]
                changed_value = (
                    not original_value if isinstance(original_value, bool)
                    else "fixture-unmatched-unit-value"
                )
                scenario["observed"]["units"][field] = changed_value
                scenario["final"]["units"][field] = changed_value
                reader = SyntheticReader("fixture-first-attempt", scenario, None)
                self.assertEqual(publication_decision(scenario, reader), "hold")
