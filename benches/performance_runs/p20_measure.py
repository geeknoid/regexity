#!/usr/bin/env python3
"""Reproduce the P20 corpus matrix inside the existing repository checkout."""

import argparse
import hashlib
import json
import os
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
PATTERN = r'(?:\w="[^"]*"|\w=\w|\w)+'
SIZE = 65_536


def repeat(seed, size):
    data = seed.encode("utf-8")
    result = (data * ((size + len(data) - 1) // len(data)))[:size]
    while True:
        try:
            result.decode("utf-8")
            return result + b"!" * (size - len(result))
        except UnicodeDecodeError:
            result = result[:-1]


def corpora():
    ascii_hit = b"status=200 path=/api/v1/users\n"
    unicode_hit = 'stat\u03bbs=200 p\u03b1th=/api/v1/users\n'.encode()
    for encoding, hit in (("ascii", ascii_hit), ("utf8", unicode_hit)):
        miss_seed = "! " if encoding == "ascii" else "\u2603 "
        miss = repeat(miss_seed, SIZE)
        edge_padding = repeat(miss_seed, SIZE - len(hit))
        yield f"{encoding}-dense", repeat(hit.decode(), SIZE)
        yield f"{encoding}-early", hit + edge_padding
        yield f"{encoding}-late", edge_padding + hit
        yield f"{encoding}-miss", miss
        yield f"{encoding}-short", hit


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label", required=True)
    parser.add_argument("--generate-only", action="store_true")
    parser.add_argument("--regime", action="append")
    parser.add_argument("--operations", nargs="+",
                        default=["count", "is-match", "find", "captures"])
    args = parser.parse_args()
    base = ROOT / "target" / "p20" / args.label
    base.mkdir(parents=True, exist_ok=True)
    recipes = []
    for regime, data in corpora():
        # Reconstruct cuts on character boundaries for UTF-8 edge fixtures.
        data.decode("utf-8")
        path = base / f"{regime}.txt"
        path.write_bytes(data)
        recipes.append({
            "regime": regime,
            "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
            "path": str(path.relative_to(ROOT)),
        })
        if args.generate_only or (args.regime and regime not in args.regime):
            continue
        subprocess.run([
            "python3", "tools/focused-instructions/run.py",
            "--pattern", PATTERN, "--haystack", str(path),
            "--regime", regime, "--output", str(base / regime),
            "--target-dir", str(ROOT / "target" / "p20-build"),
            "--operations", *args.operations,
        ], cwd=ROOT, env=os.environ.copy(), check=True)
    (base / "corpora.json").write_text(json.dumps(recipes, indent=2) + "\n")


if __name__ == "__main__":
    main()
