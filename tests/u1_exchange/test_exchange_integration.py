from concurrent.futures import ThreadPoolExecutor
from copy import deepcopy
import unittest

from src.u1_exchange.analysis import ANALYSIS_ID, validate_analysis
from src.u1_exchange.documents import ValidationError, validate_document
from src.u1_exchange.projection import ConsentEvidence, validate_projection
from test_analysis import FIXTURES, LIMITS, ZONES, raw
from test_plans import document


class ExchangeIntegrationTests(unittest.TestCase):
    def test_c01_and_c02_confirm_the_same_fixed_fixture_bundle(self):
        fixtures = {name: fixture for name, fixture in FIXTURES.items()
                    if name not in {"EVALUATION", "LLM_REQUEST", "LLM_RESPONSE", "RELEASE"}}
        for identifier in ("urn:gta:contract:C01:1.0.0", "urn:gta:contract:C02:1.0.0"):
            release = validate_document(raw(FIXTURES["RELEASE"]), identifier, LIMITS,
                                        release_fixtures=fixtures)
            self.assertEqual(len(release.body["contracts"]), 6)
            changed = deepcopy(FIXTURES["RELEASE"])
            changed["contracts"][1] = changed["contracts"][0]
            with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                validate_document(raw(changed), identifier, LIMITS, release_fixtures=fixtures)

    def test_structure_projection_and_analysis_are_composable(self):
        policy = document("C04", FIXTURES["POLICY"])
        analysis = validate_document(raw(FIXTURES["ANALYSIS"]), ANALYSIS_ID, LIMITS)
        consent = ConsentEvidence(policy.body["subjectRef"], policy.digest, "CURRENT")
        path = ("chatgpt", "ANALYSIS", "chatgpt-personal-synthetic")
        validate_projection(analysis, policy, [path], [path], consent,
                            cleared_content_digests={analysis.digest})
        self.assertTrue(validate_analysis(analysis, {}, ZONES, LIMITS).summary_verified)

    def test_semantic_mutation_passes_structure_but_is_rejected(self):
        modified = deepcopy(FIXTURES["ANALYSIS"])
        modified["delivery"]["expectedActivityCount"] += 1
        document = validate_document(raw(modified), ANALYSIS_ID, LIMITS)
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            validate_analysis(document, {}, ZONES, LIMITS)

    def test_concurrent_evaluation_preserves_inputs_and_results(self):
        encoded = raw(FIXTURES["ANALYSIS"])
        document = validate_document(encoded, ANALYSIS_ID, LIMITS)
        original = deepcopy(document.body)
        expected = validate_analysis(document, {}, ZONES, LIMITS)
        with ThreadPoolExecutor(max_workers=4) as pool:
            results = list(pool.map(lambda _: validate_analysis(document, {}, ZONES, LIMITS), range(16)))
        self.assertEqual(results, [expected] * 16)
        self.assertEqual(document.body, original)
        changed_view = document.body
        changed_view["activities"].clear()
        self.assertEqual(validate_analysis(document, {}, ZONES, LIMITS), expected)
        self.assertEqual(raw(FIXTURES["ANALYSIS"]), encoded)
