"""Generate benchmark IDs and metadata from the original feature declarations."""
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "crates/regexity/benches/feature_cases.rs"
STRING = r'(?:r"[^"]*"|"(?:[^"\\]|\\.)*")'
ROW = re.compile(
    rf'^\s*"([^"]+)",\s*(\w+),\s*"([^"]+)",\s*({STRING}),'
    r'\s*\[([^]]*)\],\s*(\w+),\s*(\w+),\s*(Count\("[^"]*"\)|No),'
    r'\s*(\d+)(?:,\s*repeat\s+(\d+))?\s*;', re.M)


def rows():
    table = SOURCE.read_text().split("feature_suite! {", 1)[1].split("\n}", 1)[0]
    found = list(ROW.finditer(table))
    assert len(found) == 151, len(found)
    return found


def unsupported(flags, work, pattern="", corpus=""):
    if "right_to_left" in flags:
        return "regex has no right-to-left matching API"
    if "dialect = Pcre" in flags:
        syntax = (
            (r"\\[1-9]", "backreference"),
            (r"\(\?(?:[=!]|<[=!])", "lookaround"),
            (r"\(\?>", "atomic group"),
            (r"(?:[*+?]|\{\d+(?:,\d*)?\})\+", "possessive quantifier"),
        )
        for expression, construct in syntax:
            if re.search(expression, pattern):
                return f"regex does not support the source {construct}: {pattern}"
    if "dialect = JavaScript" in flags:
        if pattern != "^[A-Z]" or corpus != "Prose" or flags.strip() != "multi_line, dialect = JavaScript":
            raise ValueError("JavaScript source recipe needs an exact semantic-intersection audit")
        prose = (ROOT / "crates/regexity/benches/sherlock.txt").read_bytes()[:65536]
        if any(terminator in prose for terminator in (b"\r", b"\xe2\x80\xa8", b"\xe2\x80\xa9")):
            raise ValueError("JavaScript multiline source contains non-LF line terminators")
    if work.startswith(("push_", "io_")):
        return "this exact feature recipe has no paired regex streaming wrapper; output oracle only"
    return ""


def main():
    out = Path(sys.argv[1])
    metadata = []
    references = []
    count_spans = []
    snapshots = []
    for i, match in enumerate(rows()):
        axis, ty, name, pattern, flags, corpus, work, portable, expected, reps = match.groups()
        decoded_pattern = pattern[2:-1] if pattern.startswith('r"') else json.loads(pattern)
        reason = unsupported(flags, work, decoded_pattern, corpus)
        snapshots.append(
            f"{i} => snapshot!({ty}, {work}, FEATURES[index].corpus),")
        metadata.append(
            f"({json.dumps(work)}, {json.dumps(flags)}, {json.dumps(reason, ensure_ascii=False)})")
        if not reason:
            references.append(i)
        if work in ("count", "byte_count"):
            argument = "FEATURES[index].corpus.bytes()" if work == "byte_count" else "FEATURES[index].corpus.text()"
            count_spans.append(
                f"{i} => Some({ty}.find_iter({argument}).map(|m| (m.start(), m.end())).collect()),")
    for i in range(151, 157):
        metadata.append('("set", "", "")')
        references.append(i)
    (out / "metadata.rs").write_text(
        "pub const METADATA: &[(&str, &str, &str)] = &[\n"
        + ",\n".join(metadata) + "\n];\n")
    benches = []
    for engine, indices in (("baseline", range(157)), ("reference", references)):
        benches.append("#[library_benchmark(setup = setup)]")
        benches.extend(f"#[bench::case{i:03}({i})]" for i in indices)
        benches.append(
            f"fn {engine}(input: &'static Input) -> usize {{ black_box(input.{engine}()) }}")
    (out / "benches.rs").write_text("\n".join(benches) + "\n")
    (out / "count_spans.rs").write_text(
        "pub(super) fn count_spans(index: usize) -> Option<Vec<(usize, usize)>> {\n"
        "match index {\n" + "\n".join(count_spans) + "\n_ => None,\n}\n}\n")
    (out / "native_snapshots.rs").write_text(
        "pub(super) fn native_snapshot(index: usize) -> serde_json::Value {\n"
        "match index {\n" + "\n".join(snapshots)
        + "\n_ => set_snapshot(index),\n}\n}\n")


if __name__ == "__main__":
    main()
