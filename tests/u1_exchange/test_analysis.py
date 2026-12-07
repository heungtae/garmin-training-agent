from copy import deepcopy
import json
from pathlib import Path
import unittest
from zoneinfo import ZoneInfo

from src.u1_exchange.analysis import ANALYSIS_ID, DetailRead, validate_analysis
from src.u1_exchange.documents import InputLimits, ValidationError, document_digest, validate_document
from src.u1_exchange.numeric_period import QualifiedZone
from src.u1_exchange.projection import WITHHELD


FIXTURES = json.loads(
    (Path(__file__).resolve().parents[1] / "u1/contract-cases.json").read_text(encoding="utf-8")
)["fixtures"]
LIMITS = InputLimits(20000, 20)
SEOUL = ZoneInfo("Asia/Seoul")
ZONES = {SEOUL.key: QualifiedZone("synthetic-tzdb", SEOUL)}


def raw(body):
    return json.dumps(body, ensure_ascii=False).encode()


def artifact_key(descriptor):
    return tuple(descriptor["artifact"][name] for name in ("storeAlias", "objectId", "versionRef"))


class AnalysisTests(unittest.TestCase):
    def setUp(self):
        self.root = deepcopy(FIXTURES["ANALYSIS_PARTITIONED"])
        self.reads = {artifact_key(descriptor): DetailRead(descriptor["artifact"]["versionRef"],
                                                        raw(FIXTURES[f"DETAIL_{index}"]))
                      for index, descriptor in enumerate(self.root["detailArtifacts"])}

    def check(self):
        return validate_analysis(validate_document(raw(self.root), ANALYSIS_ID, LIMITS),
                                 self.reads, ZONES, LIMITS)

    def replace_detail(self, index, detail):
        descriptor = self.root["detailArtifacts"][index]
        descriptor["artifact"]["digest"] = document_digest(detail)
        self.reads[artifact_key(descriptor)] = DetailRead(descriptor["artifact"]["versionRef"], raw(detail))

    def test_partitioned_overlap_is_valid(self):
        result = self.check()
        self.assertEqual(result.effective_completeness, "COMPLETE")
        self.assertTrue(result.summary_verified)

    def test_descriptor_count_order_and_identity(self):
        descriptors = deepcopy(self.root["detailArtifacts"])
        for values in ([descriptors[1], descriptors[0]], [descriptors[0], descriptors[0]],
                       [descriptors[0], {**descriptors[1], "activityCount": 2}]):
            self.root["detailArtifacts"] = values
            with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                self.check()

    def test_detail_lineage_and_duplicate_activity(self):
        for edit in ("subject", "duplicate", "time", "count"):
            with self.subTest(edit=edit), self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                detail = deepcopy(FIXTURES["DETAIL_1"])
                if edit == "subject":
                    detail["subjectRef"] = "other-synthetic"
                elif edit == "duplicate":
                    detail["activities"][0] = deepcopy(FIXTURES["DETAIL_0"]["activities"][0])
                elif edit == "time":
                    detail["activities"][0]["startedAt"] = "2026-11-16T06:00:00+09:00"
                else:
                    detail["partCount"] = 3
                self.replace_detail(1, detail)
                self.check()

    def test_read_failure_unknown_version_or_digest_mismatch(self):
        descriptor = self.root["detailArtifacts"][1]
        key = artifact_key(descriptor)
        for read in (DetailRead(key[2], None), DetailRead(None, raw(FIXTURES["DETAIL_1"])),
                     DetailRead(key[2], raw(FIXTURES["DETAIL_0"]))):
            self.reads[key] = read
            with self.subTest(read=read):
                result = self.check()
                self.assertEqual((result.source_completeness, result.effective_completeness, result.code),
                                 ("COMPLETE", "PARTIAL", "SOURCE_INCOMPLETE"))
                self.assertEqual(result.failed_part_ranges, ((1, 2),))
                self.assertFalse(result.summary_verified)

    def test_missing_descriptor_and_partial_source(self):
        self.root["completeness"] = "PARTIAL"
        self.root["missingPeriods"] = [self.root["period"]]
        self.assertEqual(self.check().effective_completeness, "PARTIAL")
        self.assertTrue(self.check().summary_verified)
        self.root["detailArtifacts"].pop(0)
        self.assertEqual(self.check().failed_part_ranges, ((0, 1),))

    def test_empty_and_never_collected(self):
        self.root = deepcopy(FIXTURES["ANALYSIS"])
        self.root["activities"] = self.root["summaryBySport"] = []
        self.root["delivery"]["expectedActivityCount"] = 0
        self.root["completeness"] = "EMPTY"
        self.assertEqual(self.check().effective_completeness, "EMPTY")
        self.root.update(completeness="NEVER_COLLECTED", sourceCollectedAt=None,
                         missingPeriods=[self.root["period"]])
        self.assertEqual(self.check().effective_completeness, "NEVER_COLLECTED")

    def test_exact_sum_and_supported_activity_calculation(self):
        self.root["summaryBySport"][0]["distance"]["quantity"]["value"] = "4000.000001"
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            self.check()

        self.setUp()
        detail = deepcopy(FIXTURES["DETAIL_1"])
        metrics = detail["activities"][0]["metrics"]
        for field in ("distance", "pace", "speed"):
            metrics[field] = dict(WITHHELD)
        self.replace_detail(1, detail)
        for wrong in (self.root["summaryBySport"][0]["distance"],
                      {**WITHHELD, "state": "not_applicable"}):
            with self.subTest(wrong=wrong["state"]), self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                self.root["summaryBySport"][0]["distance"] = wrong
                self.check()
        self.root["summaryBySport"][0]["distance"] = dict(WITHHELD)
        self.assertTrue(self.check().summary_verified)

        self.root = deepcopy(FIXTURES["ANALYSIS"])
        for field in ("distance", "duration", "heartRate"):
            metrics = deepcopy(FIXTURES["ANALYSIS"]["activities"][0]["metrics"])
            metrics[field].update(state="computed", calculationBasis="unsupported synthetic basis")
            self.root["activities"][0]["metrics"] = metrics
            with self.subTest(field=field), self.assertRaisesRegex(ValidationError, "DEPENDENCY_UNQUALIFIED"):
                self.check()

    def test_activity_order_preserves_fractional_seconds_past_microseconds(self):
        detail_0, detail_1 = deepcopy(FIXTURES["DETAIL_0"]), deepcopy(FIXTURES["DETAIL_1"])
        detail_0["activities"][0]["startedAt"] = "2026-11-16T07:00:00.0000002+09:00"
        detail_1["activities"][0]["startedAt"] = "2026-11-16T07:00:00.0000001+09:00"
        self.replace_detail(0, detail_0)
        self.replace_detail(1, detail_1)
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            self.check()

        root = deepcopy(FIXTURES["ANALYSIS"])
        root["period"]["timezone"] = "UTC"
        zone = ZoneInfo("UTC")
        zones = {zone.key: QualifiedZone("synthetic-tzdb", zone)}
        results = []
        for stamp in ("2026-11-16T07:00:00Z", "2026-11-16T07:00:00z"):
            root["activities"][0]["startedAt"] = stamp
            document = validate_document(raw(root), ANALYSIS_ID, LIMITS)
            results.append(validate_analysis(document, {}, zones, LIMITS))
            self.assertEqual(document.body["activities"][0]["startedAt"], stamp)
        self.assertEqual(results[0], results[1])
