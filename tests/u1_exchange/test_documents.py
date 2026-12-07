from hashlib import sha256
import json
import unittest

from src.u1_exchange.documents import InputLimits, ValidationError, document_digest, validate_document


SCHEMA = "urn:gta:contract:common:1.0.0"
LIMITS = InputLimits(4096, 12)


class DocumentTests(unittest.TestCase):
    def test_single_bom_and_whitespace(self):
        self.assertEqual(validate_document(b'\xef\xbb\xbf\r\n{} ', SCHEMA, LIMITS).body, {})

    def test_strict_json(self):
        samples = (b'{"x":0,"x":1}', b'{} {}', b'[]', b'"object"', b'{"x":',
                   b'{"x":NaN}', b'{"x":Infinity}', b'{"x":1e999}',
                   b'\xef\xbb\xbf\xef\xbb\xbf{}', b'{"x":"\xff"}')
        for raw in samples:
            with self.subTest(raw=raw), self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                validate_document(raw, SCHEMA, LIMITS)

    def test_invalid_unicode(self):
        for raw in (br'{"x":"\ud800"}', br'{"\udfff":0}'):
            with self.subTest(raw=raw), self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                validate_document(raw, SCHEMA, LIMITS)

    def test_limits(self):
        for limits, code in ((None, "DEPENDENCY_UNQUALIFIED"),
                             (InputLimits(1, 12), "RESOURCE_LIMIT"),
                             (InputLimits(4096, 1), "RESOURCE_LIMIT")):
            with self.subTest(limits=limits), self.assertRaisesRegex(ValidationError, code):
                validate_document(b'{"x":[]}', SCHEMA, limits)
        validate_document(b'{"x":"[\\\"{}]"}', SCHEMA, InputLimits(100, 1))

    def test_registered_schema_and_version(self):
        for identifier in ("urn:gta:contract:C03:2.0.0", "https://example.invalid/schema",
                           "urn:gta:contract:C03:1.0.0#/$defs/Activity",
                           "urn:gta:contract:C03:1.0.0"):
            with self.subTest(identifier=identifier), self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                validate_document(b'{"private":"synthetic-sensitive"}', identifier, LIMITS)

    def test_jcs_numbers_and_utf16_sorting(self):
        expected = '{"a":[0,0.000001,1e-7,1e+21,9007199254740992,333333333.3333333],"😀":1,"\ue000":2}'
        raw = '{"\ue000":2,"😀":1,"a":[-0.0,1e-6,0.0000001,1e21,9007199254740992,333333333.33333329]}'
        actual = validate_document(raw.encode(), SCHEMA, LIMITS).digest
        self.assertEqual(actual, "sha256:" + sha256(expected.encode()).hexdigest())

    def test_digest_ignores_serialization_and_preserves_identifiers(self):
        first = validate_document('{"a":"0001","b":"한😀"}'.encode(), SCHEMA, LIMITS)
        reordered = validate_document(json.dumps({"b": "한😀", "a": "0001"}).encode(), SCHEMA, LIMITS)
        self.assertEqual(first.digest, reordered.digest)
        self.assertNotEqual(first.digest, document_digest({"a": "1", "b": "한😀"}))
