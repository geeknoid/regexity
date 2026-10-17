"""Independent bindings for the finite native source manifest, not measured wins."""

import hashlib
import json
from pathlib import Path
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "benches/performance_runs/native_source_inventory.json"


class NativeSourceInventoryTests(unittest.TestCase):
    def setUp(self):
        self.inventory = json.loads(MANIFEST.read_text())
        self.cargo = ROOT / "crates/regexity/Cargo.toml"

    def test_all_explicit_cargo_bench_targets_have_one_exact_source_binding(self):
        cargo = tomllib.loads(self.cargo.read_text())
        expected = {bench["name"] for bench in cargo["bench"]}
        targets = self.inventory["targets"]
        self.assertEqual(len(expected), 22)
        self.assertEqual(len(targets), 22)
        self.assertEqual({target["name"] for target in targets}, expected)
        authority = self.inventory["authority"]
        self.assertEqual(authority["path"], str(self.cargo.relative_to(ROOT)))
        self.assertEqual(authority["sha256"], hashlib.sha256(self.cargo.read_bytes()).hexdigest())
        self.assertEqual(authority["explicit_bench_targets"], 22)
        for target in targets:
            path = ROOT / target["source"]
            self.assertEqual(path, ROOT / "crates/regexity/benches" / (target["name"] + ".rs"))
            self.assertEqual(target["source_sha256"], hashlib.sha256(path.read_bytes()).hexdigest())

    def test_companion_recipe_and_shared_case_sources_are_hash_bound(self):
        bindings = self.inventory["companion_source_sha256"]
        self.assertEqual(len(bindings), 19)
        for path in (
            "crates/regexity/benches/feature_cases.rs",
            "crates/regexity/benches/customer_suite.rs",
            "crates/regexity/benches/p12_family_attribution.sh",
            "crates/regexity_bench_corpus/build.rs",
            "tools/p12-instructions/src/lib.rs",
            "tools/pike-instructions/benches/attribution.rs",
        ):
            self.assertIn(path, bindings)
        for path, expected in bindings.items():
            self.assertEqual(hashlib.sha256((ROOT / path).read_bytes()).hexdigest(), expected, path)

    def test_source_inventory_cannot_claim_unified_applicability_or_measured_acceptance(self):
        authority = self.inventory["authority"]
        self.assertEqual(authority["measurement_status"], "source_inventory_only")
        self.assertIsNone(authority["applicable_pair_denominator"])
        self.assertTrue(authority["denominator_blockers"])
        targets = {target["name"]: target for target in self.inventory["targets"]}
        self.assertEqual(targets["features"]["streaming"]["jobs"], 14)
        self.assertEqual(targets["features"]["rtl"]["literal_jobs_potentially_pairable"], 12)
        self.assertEqual(len(targets["performance"]["streaming_customer_jobs"]), 3)
        self.assertFalse(targets["compile_time"]["matching_ir"])
        self.assertFalse(targets["codegen"]["matching_ir"])
        self.assertIn("217464", self.inventory["rules"]["corpus"])

    def test_pike_scoped_memberships_are_not_replaced_by_the_optional_alias_union(self):
        target = next(
            target for target in self.inventory["targets"]
            if target["name"] == "pike_count_attribution"
        )
        scopes = target["scopes"]
        self.assertEqual(sum(scope["memberships"] for scope in scopes), 1872)
        self.assertEqual(target["scope_memberships"], 1872)
        for scope in scopes:
            expected = (
                len(scope["cases"]) * len(scope["lengths"]) *
                len(scope["regimes"]) * len(scope["variants"])
            )
            self.assertEqual(scope["memberships"], expected, scope["name"])
        self.assertEqual(target["aliases"]["optional_union_requested_keys"], 1424)
        self.assertNotEqual(target["scope_memberships"], target["aliases"]["optional_union_requested_keys"])


if __name__ == "__main__":
    unittest.main()
