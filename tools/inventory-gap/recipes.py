#!/usr/bin/env python3
"""Resolve the source's exact transform vocabulary and check native input hashes."""

import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "benches/performance_runs/inventory_gap"
OPERATIONS = {
    "Model::Count": {"regexity": "Regex::count", "regex": "find_iter().count()"},
    "Model::CountSpans": {"regexity": "Regex::count_span_bytes", "regex": "find_iter().map(len).sum()"},
    "Model::CountCaptures": {
        "regexity": "count_captures: captures_read_at + participating_len",
        "regex": "count_reference_captures: captures_read_at + populated locations",
    },
    "Model::Grep": {"regexity": "bstr lines().filter(Regex::is_match).count()",
                    "regex": "bstr lines().filter(is_match).count()"},
    "Model::GrepCaptures": {
        "regexity": "bstr lines + count_captures_with_locations; source location reuse",
        "regex": "bstr lines + count_reference_captures; source per-line locations",
    },
    "matches": {"regexity": "original native RegexSet::matches(h).iter().count()",
                "regex": "RegexSet::matches(h).into_iter().count()"},
    "is_match": {"regexity": "usize::from(original native RegexSet::is_match(h))",
                 "regex": "usize::from(RegexSet::is_match(h))"},
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def materialize(cell):
    source = cell["input_recipe"]
    if source.startswith("file:"):
        path = source.removeprefix("file:").split(";")[0]
        recipe = {"file": path}
        data = (ROOT / path).read_bytes()
        recipe["source_sha256"] = sha(data)
    elif source.startswith("Inline("):
        text = json.loads(source[len("Inline("):-1])
        recipe = {"text": text}
        data = text.encode()
    elif source.startswith("Repeat {"):
        match = re.fullmatch(r'Repeat \{ contents: ("(?:\\.|[^"])*"), n: (\d+) \}', source)
        if match is None:
            raise ValueError(source)
        text, count = json.loads(match[1]), int(match[2])
        recipe = {"repeat": {"text": text, "count": count}}
        data = text.encode() * count
    else:
        match = re.fullmatch(
            r'File \{ path: ("(?:\\.|[^"])*"), utf8_lossy: (true|false), '
            r'line_start: (None|Some\(\d+\)), line_end: (None|Some\(\d+\)) \}', source)
        if match is None:
            raise ValueError(source)
        path = "crates/regexity_bench_corpus/fixtures/" + json.loads(match[1])
        data = (ROOT / path).read_bytes()
        recipe = {"file": path, "source_sha256": sha(data), "utf8_lossy": match[2] == "true"}
        if recipe["utf8_lossy"]:
            data = data.decode("utf-8", errors="replace").encode()
        start = None if match[3] == "None" else int(match[3][5:-1])
        end = None if match[4] == "None" else int(match[4][5:-1])
        recipe.update(line_start=start, line_end=end, line_split="LF; terminators retained; end exclusive; slice after utf8_lossy")
        if start is not None or end is not None:
            pieces = data.split(b"\n")
            lines = [piece + b"\n" for piece in pieces[:-1]]
            if pieces[-1]:
                lines.append(pieces[-1])
            data = b"".join(lines[start:end])
    assert len(data) == cell["input_bytes"], cell["id"]
    assert sha(data) == cell["input_sha256"], cell["id"]
    recipe.update(effective_bytes=len(data), effective_sha256=sha(data),
                  verified_against_native_source_input=True)
    return recipe


def main():
    manifest = OUTPUT / "manifest.json"
    content = json.loads(manifest.read_text())
    for cell in content["cells"]:
        cell["input"] = materialize(cell)
        cell["native_operations"] = OPERATIONS[cell["model"]]
    manifest.write_text(json.dumps(content, indent=2) + "\n")
    for path in sorted(OUTPUT.glob("[0-9][0-9].json")):
        cell = json.loads(path.read_text())
        cell["input"] = materialize(cell)
        cell["native_operations"] = OPERATIONS[cell["model"]]
        if "observed" in cell:
            observed = cell["observed"]
            engine_parity = observed["ours_answer"] == observed["reference_answer"]
            expected_parity = (observed["reference_answer"] == cell["expected"]
                               if "expected" in cell else None)
            cell["engine_parity"] = engine_parity
            cell["source_expected_parity"] = expected_parity
            if not engine_parity:
                cell["status"] = "measured-engine-semantic-mismatch"
            elif expected_parity is False:
                cell["status"] = "measured-engine-parity-matched-source-expected-mismatch"
            else:
                cell["status"] = "measured-parity-matched"
        path.write_text(json.dumps(cell, indent=2) + "\n")
    print(f"Resolved and hash-checked {len(content['cells'])} concrete source input recipes")


if __name__ == "__main__":
    main()
