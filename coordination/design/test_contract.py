"""Validate the proposed IPC shape against synthetic and historical cases."""

import json
import re
from copy import deepcopy
from datetime import datetime
from pathlib import Path
import unittest

from jsonschema import Draft202012Validator, FormatChecker, ValidationError

DESIGN = Path(__file__).resolve().parent
SCHEMA = json.loads((DESIGN / "contract.schema.json").read_bytes())
EXAMPLES = json.loads((DESIGN / "examples.json").read_bytes())
CASES = {case["name"]: case for case in EXAMPLES["examples"]}
FORMATS = FormatChecker()
DNS_OUTCOMES = {
    ("already_clear", "no_cache_entries"): ("zero", "zero"),
    ("verified", "empty_cache_observed"): ("present", "zero"),
    ("partial", "cache_entries_observed"): ("present", "present"),
    ("partial", "verification_unavailable"): ("present", "unknown"),
    ("partial", "execution_unconfirmed"): ("present", "unknown"),
    ("failed", "precheck_unavailable"): ("unknown", "unknown"),
    ("failed", "could_not_start"): ("present", "unknown"),
    ("failed", "windows_rejected"): ("present", "unknown"),
}


@FORMATS.checks("date-time", raises=ValueError)
def report_timestamp(value):
    if not isinstance(value, str):
        return True
    if not re.fullmatch(
        r"\d{4}-\d{2}-\d{2}[Tt](?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d"
        r"(?:\.\d+)?(?:[Zz]|[+-](?:[01]\d|2[0-3]):[0-5]\d)",
        value,
        flags=re.ASCII,
    ):
        return False
    datetime.fromisoformat(value.upper())
    return True


def validate(contract, value):
    validator = Draft202012Validator(
        {"$defs": SCHEMA["$defs"], "$ref": f"#/$defs/{contract}"},
        format_checker=FORMATS,
    )
    validator.validate(value)
    if contract == "performanceSample" and value["cpu_cores"] is not None:
        indices = [(core["group"], core["index"]) for core in value["cpu_cores"]]
        if len(indices) != len(set(indices)):
            raise ValidationError("Processor group and index must identify distinct cores")
    if contract == "dnsResult":
        expected = DNS_OUTCOMES.get((value["state"], value["reason"]))
        observed = tuple(
            "unknown" if count is None else "present" if count > 0 else "zero"
            for count in (value["beforeCount"], value["afterCount"])
        )
        if observed != expected:
            raise ValidationError("DNS outcome must match the reported measurements")
    if contract == "optimizationSnapshot":
        amounts = [row["working_set_bytes"] for row in value["top"]]
        if len(amounts) != min(5, value["readable"]) or amounts != sorted(amounts, reverse=True):
            raise ValidationError("Process snapshot must rank the top readable working sets")


class ContractTests(unittest.TestCase):
    def case(self, name):
        case = CASES[name]
        return case["contract"], deepcopy(case["value"])

    def test_schema_and_synthetic_examples(self):
        Draft202012Validator.check_schema(SCHEMA)
        self.assertIs(EXAMPLES["synthetic"], True)
        self.assertEqual(len(CASES), len(EXAMPLES["examples"]))
        for case in EXAMPLES["examples"]:
            with self.subTest(case["name"]):
                validate(case["contract"], case["value"])
                Draft202012Validator(SCHEMA, format_checker=FORMATS).validate(
                    case["value"]
                )

    def test_historical_shape_retains_existing_fields(self):
        contract, report = self.case("historical_report")
        report["diagnostics"]["findings"] = [{"title": "Legacy finding without a French field"}]
        report["hardware"]["new_measurement"] = None
        validate(contract, report)
        self.assertNotIn("procedures", report["diagnostics"])
        self.assertEqual(report["hardware"]["cpu_percent"], 0)

    def test_invalid_or_missing_timestamp(self):
        contract, report = self.case("historical_report")
        for timestamp in ("2026-02-30T12:00:00Z", "12:00"):
            with self.subTest(timestamp):
                report["timestamp"] = timestamp
                with self.assertRaises(ValidationError):
                    validate(contract, report)
        del report["timestamp"]
        with self.assertRaises(ValidationError):
            validate(contract, report)

    def test_procedures_are_manual_and_have_bilingual_steps(self):
        contract, original = self.case("manual_procedure")
        for field, value in (("mode", "executable"), ("steps", []), ("evidence", "  ")):
            with self.subTest(field):
                report = deepcopy(original)
                report["diagnostics"]["procedures"][0][field] = value
                with self.assertRaises(ValidationError):
                    validate(contract, report)
        report = deepcopy(original)
        del report["diagnostics"]["procedures"][0]["fr"]["steps"]
        with self.assertRaises(ValidationError):
            validate(contract, report)
        report = deepcopy(original)
        report["diagnostics"]["procedures"][0]["command"] = "synthetic-forbidden"
        with self.assertRaises(ValidationError):
            validate(contract, report)

    def test_entitlement_display_requires_edition_and_features_together(self):
        contract, original = self.case("entitled_account")
        for key in ("edition", "features"):
            with self.subTest(key):
                account = deepcopy(original)
                del account[key]
                with self.assertRaises(ValidationError):
                    validate(contract, account)
        with self.assertRaises(ValidationError):
            validate(contract, dict(original, edition="Advanced"))
        with self.assertRaises(ValidationError):
            validate(contract, dict(original, edition="Free"))
        validate(contract, dict(original, edition="Free", features=[]))
        validate(
            contract,
            dict(
                original,
                edition="Plus",
                features=["dns_repair", "performance_sample", "optimization_snapshot"],
            ),
        )

    def test_sample_bounds_and_unknowns(self):
        contract, original = self.case("sample_with_zero_and_unavailable_gpu")
        for change in (
            {"gpu_percent": 101},
            {"sample_window_ms": 0},
            {"sample_window_ms": None},
            {"cpu_cores": []},
            {"cpu_cores": [{"group": 0, "index": -1, "percent": 8}]},
            {"cpu_cores": [{"group": 0, "index": 0, "percent": -1}]},
            {
                "cpu_cores": [
                    {"group": 0, "index": 0, "percent": 1},
                    {"group": 0, "index": 0, "percent": 2},
                ]
            },
        ):
            with self.subTest(change):
                with self.assertRaises(ValidationError):
                    validate(contract, dict(original, **change))

    def test_dns_requires_literal_consent_and_only_expected_arguments(self):
        for value in (
            {},
            {"confirmed": False},
            {"confirmed": 1},
            {"confirmed": "true"},
            {"confirmed": True, "edition": "Professional"},
            {"confirmed": True, "path": "synthetic-forbidden"},
        ):
            with self.subTest(value):
                with self.assertRaises(ValidationError):
                    validate("dnsRequest", value)

    def test_dns_preserves_zero_and_unavailable_counts(self):
        for name in ("measured_dns_result", "unavailable_dns_result"):
            contract, result = self.case(name)
            validate(contract, result)
            with self.assertRaises(ValidationError):
                validate(contract, dict(result, afterCount=-1))

    def test_dns_verified_requires_an_observed_empty_cache(self):
        contract, result = self.case("measured_dns_result")
        for update in (
            {"afterCount": None},
            {"afterCount": 1},
            {"beforeCount": 0},
            {"reason": "verification_unavailable"},
        ):
            with self.subTest(update):
                with self.assertRaises(ValidationError):
                    validate(contract, dict(result, **update))

    def test_snapshot_requires_consistent_counts_and_ranking(self):
        contract, snapshot = self.case("optimization_snapshot")
        validate(contract, dict(snapshot, top=[], readable=0))
        with self.assertRaises(ValidationError):
            validate(contract, dict(snapshot, readable=0))
        with self.assertRaises(ValidationError):
            validate(contract, dict(snapshot, readable=2))
        ordered = [{"name": "synthetic-small.exe", "working_set_bytes": 64}, *snapshot["top"]]
        with self.assertRaises(ValidationError):
            validate(contract, dict(snapshot, readable=2, top=ordered))


if __name__ == "__main__":
    unittest.main()
