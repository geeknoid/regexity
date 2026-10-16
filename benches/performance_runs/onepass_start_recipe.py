#!/usr/bin/env python3
"""Replay 24 onepass cells using the bundled twelve-case original baseline subset.

Inputs, pattern recipes and historical candidate evidence come from
project_summary.json. Baseline counts are independently preserved in
onepass_baseline_compact.json with the original report SHA256 and commit.
Requires gungraun-runner 0.19.4 and Valgrind on PATH, unless --generate-only.
New results default to target/performance-replay; original reports are untouched.
"""

import sys

from replay import main


if __name__ == "__main__":
    sys.exit(main(["--family", "onepass", *sys.argv[1:]]))
