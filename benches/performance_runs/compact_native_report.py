#!/usr/bin/env python3
"""Replace embedded native profile bodies with verified instruction fingerprints."""

import argparse
import base64
import json
from pathlib import Path
import zlib

from canonical_inventory import load_reports
from family_replay import ROOT, save, sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--git-report", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if not args.output.resolve().is_relative_to(ROOT):
        parser.error("output must remain inside repository")
    [(origin, raw)] = load_reports([], [args.git_report])
    report = json.loads(raw)
    count = 0
    fingerprints = set()
    for row in report["cells"]:
        for profile in row.get("native_profiles", {}).values():
            data = zlib.decompress(base64.b64decode(profile.pop("zlib_base64"), validate=True))
            if sha(data) != profile["sha256"]:
                raise ValueError(f"profile hash differs: {row['id']}")
            lines = data.splitlines(keepends=True)
            events = next(line.split()[1:] for line in lines if line.startswith(b"events:"))
            values = next(line.split()[1:] for line in lines if line.startswith(b"summary:"))
            if int(values[events.index(b"Ir")]) != profile["Ir"]:
                raise ValueError(f"profile instructions differ: {row['id']}")
            header = []
            for line in lines:
                if line.startswith((b"ob=", b"fl=", b"fn=")):
                    break
                header.append(line)
            profile.update(
                uncompressed_bytes=len(data), header_sha256=sha(b"".join(header)),
                events=b" ".join(events).decode("ascii"),
                summary=b" ".join(values).decode("ascii"),
            )
            fingerprints.add(profile["sha256"])
            count += 1
    report["profile_delivery"] = {
        "source_report": origin, "source_report_sha256": sha(raw),
        "verified_profile_records": count,
        "unique_verified_profiles": len(fingerprints),
        "format": "decoded SHA256, named region, instruction count and header SHA256; no raw bodies",
    }
    save(args.output, report)
    print(f"{len(report['cells'])} records; {count} profile records, "
          f"{len(fingerprints)} unique verified profiles")


if __name__ == "__main__":
    main()
