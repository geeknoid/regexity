"""Shared frozen-source and private-executable contract for native collectors."""

from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import stat
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from pike_native import BASELINE, PRODUCTION, production_fingerprint, require_source


class NativeBuildFailure(RuntimeError):
    """The compiler exited unsuccessfully; source/provenance guards did not fail."""


class NativeProfileFailure(RuntimeError):
    """A native invocation failed after both frozen-source guards passed."""

    def __init__(self, returncode, log):
        super().__init__(f"native profile failed ({returncode}): {log}")
        self.returncode = returncode


def sha(data):
    return hashlib.sha256(data).hexdigest()


def instruction_count(data, label):
    """Read one unambiguous, positive named-region instruction summary."""
    lines = data.decode().splitlines()
    events = [line.split()[1:] for line in lines if line.startswith("events:")]
    summaries = [line.split()[1:] for line in lines if line.startswith("summary:")]
    if (len(events) != 1 or len(summaries) != 1 or "Ir" not in events[0]
            or len(set(events[0])) != len(events[0])
            or not events[0].index("Ir") < len(summaries[0]) <= len(events[0])
            or any(not re.fullmatch(r"[0-9]+", value) for value in summaries[0])):
        raise ValueError(f"malformed named-region raw instruction profile: {label}")
    instructions = int(summaries[0][events[0].index("Ir")])
    if instructions <= 0:
        raise ValueError(f"raw instruction profile requires positive Ir (strictly positive): {label}")
    return instructions


def tool_fingerprint(env=None):
    env = os.environ if env is None else env

    def command(arguments):
        return subprocess.check_output(arguments, cwd=ROOT, env=env, text=True).strip()

    tools, launchers = {}, {}
    for name in ("cargo", "rustc", "valgrind", "gungraun-runner"):
        located = shutil.which(name, path=env.get("PATH", os.defpath))
        if located is None:
            raise RuntimeError(f"required tool not found: {name}")
        launchers[name] = located
        path = Path(located).resolve()
        tools[name] = {"path": str(path), "sha256": sha(path.read_bytes())}
    sysroot = Path(command([launchers["rustc"], "--print", "sysroot"])).resolve()
    for name in ("rustc", "cargo"):
        actual = (sysroot / "bin" / name).resolve()
        if not actual.is_file():
            raise RuntimeError(f"selected Rust toolchain lacks actual {name}: {actual}")
        if command([str(actual), "-vV"]) != command([launchers[name], "-vV"]):
            raise RuntimeError(f"selected {name} does not match the rustc sysroot toolchain")
        if str(actual) != tools[name]["path"]:
            tools[name + "_launcher"] = tools[name]
        tools[name] = {"path": str(actual), "sha256": sha(actual.read_bytes())}
    drivers = sorted({path.resolve() for pattern in ("librustc_driver-*.so", "librustc_driver-*.dylib")
                      for path in (sysroot / "lib").glob(pattern) if path.is_file()})
    if len(drivers) != 1:
        raise RuntimeError("selected Rust sysroot must contain one compiler-driver library")
    driver = drivers[0]
    if sys.platform.startswith("linux"):
        linked = command(["ldd", tools["rustc"]["path"]])
        loaded = re.findall(r"^\s*librustc_driver[^\s]* => (/\S+) \(", linked, re.MULTILINE)
        if len(loaded) != 1 or Path(loaded[0]).resolve() != driver:
            raise RuntimeError("loaded rustc driver differs from the selected sysroot library")
    tools["rustc_driver"] = {"path": str(driver), "sha256": sha(driver.read_bytes())}
    valgrind = Path(tools["valgrind"]["path"])
    directories = ({Path(env["VALGRIND_LIB"]).resolve()} if env.get("VALGRIND_LIB") else
                   {valgrind.parent.parent / "libexec/valgrind",
                    valgrind.parent.parent / "lib/valgrind"})
    engines = sorted({path.resolve() for directory in directories
                      for pattern in ("callgrind-*", "vgpreload_core-*", "vgpreload_callgrind-*")
                      for path in directory.glob(pattern) if path.is_file()})
    if not engines:
        raise RuntimeError("cannot fingerprint installed Callgrind engine and preload libraries")
    tools["callgrind"] = {str(path): sha(path.read_bytes()) for path in engines}
    if env.get("GUNGRAUN_RUNNER"):
        path = Path(env["GUNGRAUN_RUNNER"]).resolve()
        tools["runner_override"] = {"path": str(path), "sha256": sha(path.read_bytes())}
    return tools


def digest(value):
    return sha(json.dumps(value, sort_keys=True, separators=(",", ":")).encode())


def save(path, value):
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n")
    temporary.replace(path)


def add_stage_arguments(parser):
    parser.add_argument("--stage", choices=("baseline", "candidate", "final"), default="baseline")
    parser.add_argument("--production-ref", "--source-ref", dest="production_ref")
    parser.add_argument("--expected-source-fingerprint", "--expected-source-sha256",
                        dest="expected_source_fingerprint")
    parser.add_argument("--approved-combined-source-ref")
    parser.add_argument("--print-source-fingerprint", action="store_true")


def configure_stage(parser, args):
    if args.print_source_fingerprint:
        print(production_fingerprint())
        return None
    if args.stage != "baseline":
        if not args.production_ref or not re.fullmatch(r"[0-9a-f]{40}", args.production_ref):
            parser.error("candidate/final require an explicit full committed --production-ref")
        if not args.expected_source_fingerprint:
            parser.error("candidate/final require --expected-source-fingerprint")
    reference = args.production_ref or BASELINE
    resolved = subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", reference + "^{commit}"],
        cwd=ROOT, text=True,
    ).strip()
    if args.stage == "baseline" and resolved != BASELINE:
        parser.error("baseline production ref must remain the original baseline pin")
    if args.stage == "final":
        if args.approved_combined_source_ref != resolved:
            parser.error("final requires --approved-combined-source-ref matching the full production pin")
    elif args.approved_combined_source_ref:
        parser.error("--approved-combined-source-ref is only valid for final")
    require_committed_source(resolved)
    if args.expected_source_fingerprint and args.expected_source_fingerprint != production_fingerprint():
        parser.error("expected production source fingerprint differs")
    return resolved


def require_committed_source(reference):
    require_source(reference)
    committed = set(subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", reference, "--", *PRODUCTION],
        cwd=ROOT, text=True,
    ).splitlines())
    current = set()
    for relative in PRODUCTION:
        path = ROOT / relative
        if path.is_dir():
            current.update(str(p.relative_to(ROOT)) for p in path.rglob("*") if p.is_file())
        elif path.is_file():
            current.add(relative)
    if committed != current:
        raise RuntimeError("production path set differs from the committed source pin")


def writable_output(path):
    path = path.resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError("output must remain inside checkout")
    tracked = subprocess.check_output(
        ["git", "ls-files", "--", str(path.relative_to(ROOT))], cwd=ROOT, text=True,
    )
    if tracked:
        raise ValueError("historical tracked evidence is immutable; use a new output path")
    path.parent.mkdir(parents=True, exist_ok=True)
    return path


@contextmanager
def locked(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        yield


def environment(env):
    return {key: {"sha256": sha(value.encode())}
            if any(secret in key.upper() for secret in ("TOKEN", "PASSWORD", "SECRET", "CREDENTIAL", "AUTH", "API_KEY"))
            else value for key, value in env.items()
            if key.startswith(("CARGO", "RUST", "REGEXITY", "GAP_", "BATCH_", "GUNGRAUN",
                               "VALGRIND", "LD_", "FOCUSED_", "CORPUS_", "CC_", "CXX_",
                               "AR_", "PKG_CONFIG"))
            or key in ("PATH", "HOME", "LANG", "LC_ALL", "TZ", "CC", "CXX", "AR",
                       "LD", "CFLAGS", "CXXFLAGS", "LDFLAGS", "LIBRARY_PATH", "TMPDIR")}


class FrozenSource:
    def __init__(self, args, reference, package, env, extra=()):
        self.args, self.reference, self.package, self.env = args, reference, package, env.copy()
        self.extra = tuple(extra) + (Path(__file__), ROOT / "benches/performance_runs/pike_native.py",
                                    ROOT / "build.rs")
        self.identity = self.current()
        sources = list(self.identity["source_sha256"])
        if subprocess.check_output(["git", "diff", "HEAD", "--", *sources], cwd=ROOT):
            raise ValueError("native harness and source adapters must be committed before collection")
        tracked = set(subprocess.check_output(
            ["git", "ls-files", "--", *sources], cwd=ROOT, text=True,
        ).splitlines())
        if tracked != set(sources):
            raise ValueError("native harness contains uncommitted/untracked source paths")
        if self.identity["production_fingerprint"] != production_fingerprint():
            raise RuntimeError("production changed while freezing identity")
        self.assert_frozen()

    def current(self):
        paths = set(self.extra)
        for relative in PRODUCTION:
            path = ROOT / relative
            if path.is_dir():
                paths.update(p for p in path.rglob("*") if p.is_file())
            elif path.is_file():
                paths.add(path)
        paths.update(path for path in self.package.rglob("*")
                     if path.is_file() and "target" not in path.relative_to(self.package).parts
                     and (path.suffix in (".rs", ".py", ".toml", ".lock") or path.name == "Cargo.lock"))
        sources = {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in sorted(paths)}
        tools = tool_fingerprint(self.env)
        for name, arguments in (("rustc", ["-vV"]), ("cargo", ["-V"]),
                                ("valgrind", ["--version"]), ("gungraun-runner", ["--version"])):
            executable = shutil.which(name, path=self.env["PATH"])
            if executable is None:
                raise RuntimeError(f"required tool not found: {name}")
            version = subprocess.check_output([executable, *arguments], cwd=ROOT,
                                              env=self.env, text=True).strip()
            tools[name]["version"] = version
        if tools["valgrind"]["version"] != "valgrind-3.26.0" or "0.19.4" not in tools["gungraun-runner"]["version"]:
            raise RuntimeError("require pinned Valgrind 3.26.0 and Gungraun 0.19.4")
        archive = ROOT / "target/tools/valgrind-3.26.0.tar.bz2"
        if archive.exists():
            archive_sha = sha(archive.read_bytes())
            if archive_sha != "8d54c717029106f1644aadaf802ab9692e53d93dd015cbd19e74190eba616bd7":
                raise ValueError("Valgrind source archive differs from pinned sourceware release")
            tools["valgrind"]["source_archive_sha256"] = archive_sha
        return {
            "stage": self.args.stage, "production_ref": self.reference,
            "production_fingerprint": production_fingerprint(),
            "fingerprint_algorithm": "pike_native.production_fingerprint-v1",
            "expected_source_fingerprint": self.args.expected_source_fingerprint,
            "approved_combined_source_ref": self.args.approved_combined_source_ref,
            "source_sha256": sources, "tools": tools, "environment": environment(self.env),
            "host": {"system": platform.platform(), "machine": platform.machine(),
                     "affinity": sorted(os.sched_getaffinity(0))},
        }

    def assert_frozen(self):
        require_committed_source(self.reference)
        if self.current() != self.identity:
            raise RuntimeError("source, harness, tool, or environment changed during collection/resume")
        expected = self.args.expected_source_fingerprint
        if expected and expected != self.identity["production_fingerprint"]:
            raise RuntimeError("expected production fingerprint differs")

    def resume(self, previous):
        self.assert_frozen()
        if previous != self.identity:
            raise ValueError("resume identity differs: source/stage/harness/tools/environment")

    def build(self, invocation, env, directory, name, recipe):
        directory.mkdir(mode=0o700, parents=True, exist_ok=True)
        directory.chmod(0o700)
        target = Path(env["CARGO_TARGET_DIR"])
        identity = {"frozen": digest(self.identity), "recipe": digest(recipe),
                    "environment": environment(env)}
        log = directory / f"{name}-build.log"
        with locked(target / ".native-source-snapshot.lock"):
            self.assert_frozen()
            with log.open("w") as stream:
                result = subprocess.run([*invocation, "--message-format=json"], cwd=ROOT,
                                        env=env, stdout=stream, stderr=subprocess.STDOUT, check=False)
            self.assert_frozen()
            if result.returncode:
                raise NativeBuildFailure(f"native build failed ({result.returncode}): {log}")
            artifacts = [json.loads(line) for line in log.read_text().splitlines() if line.startswith("{")]
            binaries = [Path(record["executable"]) for record in artifacts
                        if record.get("reason") == "compiler-artifact" and record.get("executable")
                        and record["target"]["name"] == name]
            if len(binaries) != 1:
                raise RuntimeError(f"build lacks unique native executable: {name}")
            executable_bytes = binaries[0].read_bytes()
            binary_sha = sha(executable_bytes)
            destination = directory / f"{name}-{digest(identity)}-{binary_sha}"
            if not destination.exists():
                with destination.open("xb") as stream:
                    stream.write(executable_bytes)
                destination.chmod(0o555)
            record = {**identity, "name": name, "path": str(destination.relative_to(ROOT)), "sha256": binary_sha}
            save(directory / f"{name}-executable.json", record)
            self.verify_binary(record)
            return destination, record

    def verify_binary(self, record, recipe=None):
        if record["frozen"] != digest(self.identity):
            raise ValueError("mixed source/harness/environment executable identity")
        if recipe is not None and record["recipe"] != digest(recipe):
            raise ValueError("executable recipe differs from the requested native contract")
        path = ROOT / record["path"]
        if not path.is_file() or sha(path.read_bytes()) != record["sha256"]:
            raise ValueError("missing or changed immutable executable")
        mode = path.stat().st_mode
        if path.is_symlink() or not stat.S_ISREG(mode) or mode & 0o222 or not mode & 0o111:
            raise ValueError("private executable must be a read-only executable regular file")
        if path.parent.stat().st_mode & 0o077:
            raise ValueError("private executable directory is group/world accessible")
        metadata = path.parent / f"{record['name']}-executable.json"
        if not metadata.is_file() or json.loads(metadata.read_text()) != record:
            raise ValueError("executable recipe/environment identity differs from its private snapshot")

    def verify_profiles(self, records, binary):
        self.assert_frozen()
        self.verify_binary(binary)
        expected = str(ROOT / binary["path"])
        for record in records.values():
            profile = ROOT / record.get("profile", record.get("profile_path", ""))
            if not profile.is_file():
                raise ValueError("missing or changed native profile during collection/resume")
            data = profile.read_bytes()
            if sha(data) != record["profile_sha256"]:
                raise ValueError("missing or changed native profile during collection/resume")
            lines = data.decode().splitlines()
            instructions = instruction_count(data, profile)
            if record.get("Ir", instructions) != instructions:
                raise ValueError("retained native profile instruction summary differs")
            header = []
            for line in data.splitlines(keepends=True):
                if line.startswith((b"ob=", b"fl=", b"fn=")):
                    break
                header.append(line)
            if record.get("header_sha256", sha(b"".join(header))) != sha(b"".join(header)):
                raise ValueError("retained native profile header hash differs")
            observed_command = next((line for line in profile.read_text().splitlines()
                                     if line.startswith("cmd:")), "")
            if observed_command != record["command"]:
                raise ValueError("stored profile executable command differs from the raw header")
            command = shlex.split(record["command"].removeprefix("cmd:").strip())
            if not command or command[0] != expected:
                raise ValueError("profile command does not identify the private measured executable")
            record["executable_sha256"] = binary["sha256"]
            record["identity_sha256"] = digest(binary)

    def profile(self, binary, record, env, home, log, selection):
        self.assert_frozen()
        self.verify_binary(record)
        if record["environment"] != environment(env):
            raise ValueError("profile environment differs from the compiled recipe identity")
        invocation = [str(binary), selection, "--nocapture", "--home", str(home)]
        with log.open("w") as stream:
            result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=stream,
                                    stderr=subprocess.STDOUT, check=False)
        self.assert_frozen()
        self.verify_binary(record)
        if result.returncode:
            raise NativeProfileFailure(result.returncode, log)
        return invocation


def stage_fields(stage, original, ours, reference, binary, profiles, parity):
    row = dict(original)
    prefix = "baseline" if stage == "baseline" else "family_candidate" if stage == "candidate" else "final"
    row.update({
        f"{prefix}_regexity_ir": ours, f"{prefix}_current_regex_ir": reference,
        f"{prefix}_executable": binary, f"{prefix}_profiles": profiles,
        f"{prefix}_parity": parity,
    })
    if stage != "final":
        row["final_regexity_ir"] = None
    return row
