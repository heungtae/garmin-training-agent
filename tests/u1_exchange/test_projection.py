from copy import deepcopy
import unittest

from src.u1_exchange.analysis import ANALYSIS_ID
from src.u1_exchange.documents import DETAIL_ID, ValidationError, validate_document
from src.u1_exchange.projection import ConsentEvidence, POLICY_ID, validate_projection
from test_analysis import FIXTURES, LIMITS, raw


class ProjectionTests(unittest.TestCase):
    def setUp(self):
        self.analysis = deepcopy(FIXTURES["ANALYSIS_DISTANCE_ONLY"])
        self.policy = deepcopy(FIXTURES["POLICY_DISTANCE_ONLY"])
        self.reader = ("chatgpt", "ANALYSIS", "chatgpt-personal-synthetic")
        self.store = ("drive", "ANALYSIS", "synthetic-store")
        self.policy["grants"].append({**deepcopy(self.policy["grants"][0]),
                                       "service": self.store[0], "targetAlias": self.store[2]})
        self.analysis["projection"].update(service=self.store[0], targetAlias=self.store[2])

    def check(self, state="CURRENT", evidence=True, cleared=True):
        policy = validate_document(raw(self.policy), POLICY_ID, LIMITS)
        self.analysis["projection"]["policyDigest"] = policy.digest
        analysis = validate_document(raw(self.analysis), ANALYSIS_ID, LIMITS)
        consent = ConsentEvidence(self.policy["subjectRef"], policy.digest, state) if evidence else None
        validate_projection(analysis, policy, [self.store], [self.reader], consent,
                            cleared_content_digests={analysis.digest} if cleared else set())

    def test_both_paths_agree_even_with_non_analysis_key(self):
        self.policy["grants"][0]["allowedFieldPaths"].append("plan.sessions")
        self.check()

    def test_omitted_reader_is_still_required(self):
        self.policy["grants"].pop(0)
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED"):
            self.check()

    def test_wider_and_narrower_grants(self):
        paths = self.policy["grants"][0]["allowedFieldPaths"]
        paths.append("activity.duration")
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED"):
            self.check()
        paths.pop()
        paths.remove("activity.distance")
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED"):
            self.check()

    def test_duplicate_or_other_purpose(self):
        grant = self.policy["grants"][0]
        self.policy["grants"].append(deepcopy(grant))
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED"):
            self.check()
        self.policy["grants"].pop()
        grant["purpose"] = "PLAN_STORAGE"
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED"):
            self.check()

    def test_current_consent_is_independent(self):
        with self.assertRaisesRegex(ValidationError, "POLICY_UNVERIFIED"):
            self.check(evidence=False)
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED"):
            self.check("REVOKED")

    def test_hidden_and_inferable_metrics_use_identical_slots(self):
        for grant in self.policy["grants"]:
            grant["allowedFieldPaths"].append("activity.intensity")
        self.analysis["projection"]["allowedFieldPaths"].append("activity.intensity")
        self.analysis["projection"]["allowedFieldPaths"].sort()
        self.check()
        metrics = self.analysis["activities"][0]["metrics"]
        metrics["pace"] = deepcopy(FIXTURES["ANALYSIS"]["activities"][0]["metrics"]["pace"])
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED"):
            self.check()

    def test_diagnostics_exclude_untrusted_content(self):
        self.analysis["activities"][0]["metrics"]["heartRate"]["sourceRef"] = "synthetic-private-value"
        with self.assertRaises(ValidationError) as caught:
            self.check()
        self.assertNotIn("synthetic-private-value", str(caught.exception))

    def test_sensitive_text_without_bound_clearance_holds_projection(self):
        self.analysis["activities"][0]["metrics"]["distance"]["sourceRef"] = "synthetic-private-value"
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED") as caught:
            self.check(cleared=False)
        self.assertNotIn("synthetic-private-value", str(caught.exception))

        self.analysis["extensions"] = {"x_note": "synthetic-forbidden-extension"}
        with self.assertRaisesRegex(ValidationError, "PERMISSION_DENIED.*extensions") as caught:
            self.check()
        self.assertNotIn("synthetic-forbidden-extension", str(caught.exception))

        detail = {**FIXTURES["DETAIL_0"], "extensions": self.analysis["extensions"]}
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID") as caught:
            validate_document(raw(detail), DETAIL_ID, LIMITS)
        self.assertNotIn("synthetic-forbidden-extension", str(caught.exception))
