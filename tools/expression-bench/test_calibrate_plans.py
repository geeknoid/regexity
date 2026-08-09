#!/usr/bin/env python3
"""Check optional zero-candidate coefficients in the calibration export."""

import unittest

from calibrate_plans import modeled_work_components


def plan():
    return {
        "density_scale": "16",
        "expected_per_byte": "2",
        "comparison_bias": "7",
        "scan_work": "32",
        "operation_work": "8",
        "setup_cost": "128",
        "capture_cost": "11",
        "expected_candidates": "2",
        "adversarial_candidates": "4",
        "expected_matches": "1",
        "adversarial_matches": "2",
        "verifier_work": "1",
        "restart_work": "1",
        "match_publication_cost": "3",
        "capture_publication_cost": "4",
        "automaton_width": "5",
        "early_termination_credit": "3",
        "limit_credit": "2",
    }


class SparseWorkTests(unittest.TestCase):
    def test_old_and_empty_exports_preserve_shared_coefficients(self):
        legacy = plan()
        self.assertEqual(
            modeled_work_components(legacy, "fixture/short-sparse"), (429.0, 0.0)
        )
        exported = {**legacy, "sparse_scan_work": "", "sparse_setup_cost": ""}
        for regime in ("short-sparse", "long-sparse", "short-dense", "long-expected"):
            with self.subTest(regime=regime):
                self.assertEqual(
                    modeled_work_components(exported, f"fixture/{regime}"),
                    modeled_work_components(legacy, f"fixture/{regime}"),
                )

    def test_overrides_change_only_zero_candidate_work(self):
        legacy = plan()
        calibrated = {**legacy, "sparse_scan_work": "5", "sparse_setup_cost": "50"}
        self.assertEqual(
            modeled_work_components(calibrated, "fixture/short-sparse"), (243.0, 0.0)
        )
        self.assertEqual(
            modeled_work_components(calibrated, "fixture/long-sparse"), (184383.0, 0.0)
        )
        for regime in ("short-dense", "long-dense", "short-expected", "long-expected"):
            with self.subTest(regime=regime):
                self.assertEqual(
                    modeled_work_components(calibrated, f"fixture/{regime}"),
                    modeled_work_components(legacy, f"fixture/{regime}"),
                )

    def test_explicit_zero_and_credits_are_not_lost(self):
        calibrated = {**plan(), "sparse_scan_work": "0", "sparse_setup_cost": "0"}
        self.assertEqual(
            modeled_work_components(calibrated, "fixture/short-sparse"), (173.0, 0.0)
        )
        calibrated["limit_credit"] = "1000"
        self.assertEqual(
            modeled_work_components(calibrated, "fixture/short-sparse"), (0.0, 0.0)
        )

    def test_invalid_override_is_rejected(self):
        calibrated = {**plan(), "sparse_scan_work": "invalid"}
        with self.assertRaises(ValueError):
            modeled_work_components(calibrated, "fixture/short-sparse")


if __name__ == "__main__":
    unittest.main()
