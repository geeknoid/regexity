"""Immutable executable snapshots for the original feature and P12 adapters."""

from contextlib import contextmanager
import fcntl
import importlib.util
import json
import os
from pathlib import Path
import shlex
import shutil
import stat
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location(
    "canonical_focused", ROOT / "tools/focused-instructions/run.py")
focused = importlib.util.module_from_spec(spec)
spec.loader.exec_module(focused)


@contextmanager
def build_lock(target):
    target.mkdir(parents=True, exist_ok=True)
    with (target / ".native-region-build.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        yield


def snapshot(original, directory, identity):
    directory.mkdir(parents=True, exist_ok=True)
    private = Path(tempfile.mkdtemp(prefix="elf-", dir=directory))
    private.chmod(0o700)
    binary = private / Path(original).name
    shutil.copy2(original, binary)
    digest = focused.digest(binary.read_bytes())
    if digest != focused.digest(Path(original).read_bytes()):
        raise RuntimeError("Cargo executable changed during locked snapshot")
    binary.chmod(0o555)
    artifact = {
        "path": str(binary.resolve()), "sha256": digest,
        "cargo_artifact": str(original), "identity": identity,
        "tools": focused.tool_fingerprint(),
    }
    focused.atomic_json(private / "artifact.json", artifact)
    (private / "artifact.json").chmod(0o444)
    verify(artifact)
    return artifact


def verify(artifact):
    binary = Path(artifact["path"])
    mode = binary.lstat().st_mode
    if not stat.S_ISREG(mode) or mode & 0o222 or mode & 0o111 != 0o111:
        raise RuntimeError("native executable must be a read-only regular ELF")
    if binary.parent.stat().st_mode & 0o077:
        raise RuntimeError("native executable directory is not private")
    if focused.digest(binary.read_bytes()) != artifact["sha256"]:
        raise RuntimeError("native executable changed")
    if json.loads((binary.parent / "artifact.json").read_text()) != artifact:
        raise RuntimeError("native artifact identity changed")
    return artifact["sha256"]


def profile_header_sha256(data):
    header = []
    for line in data.splitlines(keepends=True):
        if line.startswith((b"ob=", b"fl=", b"fn=")):
            break
        header.append(line)
    return focused.digest(b"".join(header))


def collect(artifact, invocation, env, log, home, timeout=600):
    if str(invocation[0]) != artifact["path"]:
        raise ValueError("collection must execute the private snapshot")
    before = verify(artifact)
    with log.open("w") as stream:
        try:
            result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=stream,
                                    stderr=subprocess.STDOUT, timeout=timeout, check=False)
            code = result.returncode
        except subprocess.TimeoutExpired:
            code = "timeout"
    after = verify(artifact)
    profiles = []
    for path in sorted(home.rglob("*.out")):
        data = path.read_bytes()
        text = data.decode()
        command = next((line for line in text.splitlines() if line.startswith("cmd:")), None)
        if command is None or shlex.split(command.removeprefix("cmd:"))[0] != artifact["path"]:
            raise RuntimeError("profile command does not identify the private executable")
        profiles.append({"path": str(path.relative_to(ROOT)),
                         "sha256": focused.digest(data),
                         "header_sha256": profile_header_sha256(data), "command": command})
    return code, {
        "executable_sha256_before": before, "executable_sha256_after": after,
        "executable_mode": oct(stat.S_IMODE(Path(artifact["path"]).stat().st_mode)),
        "profiles": profiles, "command": invocation,
    }
