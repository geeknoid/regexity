"""Retain generated source and ELF under the shared Cargo snapshot lock."""

import json
from pathlib import Path
import subprocess

from native_source import (
    FrozenSource, NativeBuildFailure, ROOT, digest, environment, locked, save, sha,
)


class GeneratedSource(FrozenSource):
    def snapshot_generated(self, directory, name):
        raise NotImplementedError("collector must retain its exact generated-source set")

    def build(self, invocation, env, directory, name, recipe):
        directory.mkdir(mode=0o700, parents=True, exist_ok=True)
        directory.chmod(0o700)
        identity = {"frozen": digest(self.identity), "recipe": digest(recipe),
                    "environment": environment(env)}
        log = directory / f"{name}-build.log"
        with locked(Path(env["CARGO_TARGET_DIR"]) / ".native-source-snapshot.lock"):
            self.assert_frozen()
            with log.open("w") as stream:
                result = subprocess.run([*invocation, "--message-format=json"], cwd=ROOT,
                                        env=env, stdout=stream, stderr=subprocess.STDOUT, check=False)
            self.assert_frozen()
            if result.returncode:
                raise NativeBuildFailure(f"native build failed ({result.returncode}): {log}")
            messages = [json.loads(line) for line in log.read_text().splitlines()
                        if line.startswith("{")]
            binaries = [Path(row["executable"]) for row in messages
                        if row.get("reason") == "compiler-artifact" and row.get("executable")
                        and row["target"]["name"] == name]
            if len(binaries) != 1:
                raise ValueError("build must identify exactly one native executable")
            data = binaries[0].read_bytes()
            binary_sha = sha(data)
            destination = directory / f"{name}-{digest(identity)}-{binary_sha}"
            if not destination.exists():
                with destination.open("xb") as stream:
                    stream.write(data)
                destination.chmod(0o555)
            generated = self.snapshot_generated(directory, name)
            record = {**identity, "name": name, "path": str(destination.relative_to(ROOT)),
                      "sha256": binary_sha, "generated_source_sha256": generated}
            save(directory / f"{name}-executable.json", record)
            self.verify_binary(record, recipe)
            self.assert_frozen()
            return destination, record

    def verify_binary(self, record, recipe=None):
        super().verify_binary(record, recipe)
        generated = record["generated_source_sha256"]
        if not generated:
            raise ValueError("ELF lacks same-build generated-source evidence")
        directory = (ROOT / record["path"]).parent
        for relative, expected in generated.items():
            path = ROOT / relative
            if (path.is_symlink() or not path.resolve().is_relative_to(directory.resolve())
                    or not path.is_file() or path.stat().st_mode & 0o222
                    or sha(path.read_bytes()) != expected):
                raise ValueError("missing, mutable, or changed same-build generated source")
