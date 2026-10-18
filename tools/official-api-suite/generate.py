"""Reuse original feature metadata/snapshot generation with audited companions."""

import importlib.util
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location(
    "warm_feature_metadata", ROOT / "tools/features-warmed/generate.py")
original = importlib.util.module_from_spec(spec)
spec.loader.exec_module(original)
rows = original.rows
original_unsupported = original.unsupported


def unsupported(flags, work, pattern="", corpus=""):
    if "right_to_left" in flags:
        if (flags.strip() == "right_to_left, dialect = DotNet"
                and (pattern, work) in (
                    ("y", "find_iter"), ("the", "find_iter"),
                    ("(y)", "captures"), ("(the)", "captures"),
                    ("y", "replace"), ("the", "replace"))):
            return ""
        return "missing exact RTL semantic-intersection proof"
    if work.startswith(("push_", "io_")):
        return ""
    return original_unsupported(flags, work, pattern, corpus)


original.unsupported = unsupported

if __name__ == "__main__":
    original.main()
