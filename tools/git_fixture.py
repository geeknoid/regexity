"""Isolated committed production sources for provenance contract fixtures."""

from contextlib import contextmanager
from pathlib import Path
import subprocess
import tempfile


@contextmanager
def production_checkout(root):
    target = root / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="production-fixture-", dir=target) as temporary:
        directory = Path(temporary)

        def git(*arguments):
            return subprocess.check_output(
                ["git", *arguments], cwd=directory, text=True,
                stderr=subprocess.PIPE,
            ).strip()

        git("init", "--quiet")
        git("config", "user.name", "Provenance Fixture")
        git("config", "user.email", "fixture@example.invalid")
        source = directory / "crates/regexity/src/lib.rs"
        source.parent.mkdir(parents=True)
        source.write_text("// Synthetic baseline, never performance evidence.\n")
        git("add", ".")
        git("commit", "--quiet", "-m", "Synthetic baseline")
        baseline = git("rev-parse", "HEAD")
        source.write_text("// Synthetic current source, never performance evidence.\n")
        git("add", ".")
        git("commit", "--quiet", "-m", "Synthetic current source")
        yield directory, baseline, git("rev-parse", "HEAD")
