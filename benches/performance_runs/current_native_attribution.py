"""Current paired Ir using the existing P12 and Pike native source adapters."""

from collections import defaultdict
from functools import lru_cache
import json
from pathlib import Path
import subprocess
import sys

from family_replay import ROOT, materialize, save, sha
import p12_replay

sys.path.insert(0, str(ROOT / "tools"))
from native_source import FrozenSource, NativeBuildFailure, environment


HERE = Path(__file__).resolve().parent
PIKE = ROOT / "tools/pike-instructions"


@lru_cache(maxsize=1)
def p12_contracts():
    return p12_replay.contracts()


def resolve(cell, registry):
    """Select only contracts implemented by the original attribution harnesses."""
    del registry
    if cell["family"] == "p12_family_attribution":
        if cell["operation"] == "compilation":
            return None, "native compiler contract is not a paired matching-Ir metric"
        case = p12_contracts()[cell["native_family"]]
        if cell.get("native_contract") != case:
            raise ValueError("P12 declaration differs from registered native contract")
        descriptor = cell["native_descriptor"]
        return {
            "adapter": "p12", "case": case, "variant": cell["variant"],
            "length": int(descriptor["length"]), "density": descriptor["density"],
        }, None
    if cell.get("source_family") == "pike_count_attribution":
        if cell["operation"] != "count":
            return None, "native compiler contract is not a paired matching-Ir metric"
        return {
            "adapter": "pike-count", "family": cell["family"],
            "bytes": cell["bytes"], "regime": cell["regime"],
            "variant": cell["variant"],
        }, None
    if cell["family"] in ("pike_attribution", "pike_geometric"):
        parts = cell["native_key"].split("/")
        if parts[-1] not in ("regexity", "regex"):
            return None, "original Pike native action does not declare this engine variant"
        return {
            "adapter": "pike-existing", "suite": parts[0],
            "case": "/".join(parts[1:-1]), "variant": parts[-1],
        }, None
    return None, "not an original P12/Pike attribution contract"


def checkpoint(args, report):
    save(args.output, report)


def collect_region(guard, binary, executable, env, directory, selection, prefix):
    directory.mkdir(parents=True, exist_ok=True)
    home = directory / prefix
    log = directory / (prefix + ".log")
    guard.assert_frozen()
    guard.verify_binary(executable)
    if executable["environment"] != environment(env):
        raise ValueError("native runtime environment differs from immutable build identity")
    command = [str(binary), selection, "--nocapture", "--home", str(home)]
    with log.open("w") as output:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=output,
                                stderr=subprocess.STDOUT, check=False)
    guard.assert_frozen()
    guard.verify_binary(executable)
    text = log.read_text()
    if result.returncode:
        status = "semantic_failure" if "panicked at" in text else "tool_failure"
        return None, [], {"status": status, "reason": f"native region exit {result.returncode}",
                          "diagnostic_sha256": sha(log.read_bytes())}
    records = p12_replay.raw_instructions(home)
    if len(records) != 1:
        return None, [], {"status": "collection_failure",
                          "reason": f"expected one native region; found {len(records)}"}
    guard.verify_profiles({"region": records[0]}, executable)
    evidence = sorted(set(line for line in text.splitlines()
                          if line.startswith(("PIKE_PARITY ", "P12_PARITY ",
                                              "P12_REFERENCE ", "P12_SPANS "))))
    return records[0], evidence, None


def paired(row, plan, guard, executable, profiles, parity):
    ours, reference = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
    row.update(
        status="measured", parity="matched", parity_evidence=parity,
        final_regexity_ir=ours, current_regex_ir=reference, final_reference_ir=reference,
        final_raw_profiles=profiles,
        comparison="win" if ours < reference else "loss" if ours > reference else "tie",
        provenance={
            "production_ref": guard.reference,
            "production_fingerprint": guard.identity["production_fingerprint"],
            "source_sha256": guard.identity["source_sha256"],
            "tools": guard.identity["tools"], "executables": {"paired": executable["sha256"]},
            "executable": executable, "executable_mode": "0o555",
            "private_directory_mode": "0o700", "native_plan": plan,
            "input_sha256": row.get("input_sha256"),
            "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        },
    )
    row.pop("reason", None)


def run_attribution(cells, originals, registry, args, report):
    groups = defaultdict(list)
    for row in cells:
        if row["status"] == "measured":
            continue
        original = originals[row["id"]]
        plan, _ = resolve(original, registry)
        if plan is None:
            continue
        row["attempts"] = [{"adapter": plan["adapter"], "native_plan": plan,
                            "native_proof_sha256": row["native_proof_sha256"]}]
        if plan["variant"] in ("regex", "reference"):
            row.update(status="unsupported_contract",
                       reason="source record measures only the oracle; no invented regexity variant")
            continue
        key = (plan["adapter"], plan["case"]["name"] if plan["adapter"] == "p12" else "")
        groups[key].append((row, original, plan))
    checkpoint(args, report)
    for (adapter, _), group in groups.items():
        package = p12_replay.PACKAGE if adapter == "p12" else PIKE
        env = args.env.copy()
        env["CARGO_TARGET_DIR"] = str(args.target_dir / adapter)
        if adapter == "p12":
            env["P12_GENERATED_SOURCE"] = p12_replay.generated(group[0][2]["case"])
        extra = (Path(__file__), HERE / "p12_replay.py",
                 ROOT / "crates/regexity/benches/p12_family_attribution.rs",
                 ROOT / "crates/regexity/benches/pike_count_attribution.rs",
                 ROOT / "crates/regexity/benches/pike_attribution.rs")
        guard = FrozenSource(args, args.production_ref, package, env, extra)
        directory = args.work / "attribution" / sha(repr((adapter, group[0][2])).encode())
        name = "attribution" if adapter == "pike-existing" else "native"
        build = ["cargo", "bench", "--locked", "--manifest-path",
                 str(package / "Cargo.toml"), "--bench", name, "--no-run"]
        try:
            binary, executable = guard.build(build, env, directory / "elf", name,
                                             {"adapter": adapter, "plan": group[0][2]})
        except NativeBuildFailure as error:
            for row, _, _ in group:
                row.update(status="compile_failure", reason=str(error),
                           diagnostic_sha256=sha((directory / "elf" / (name + "-build.log")).read_bytes()))
            checkpoint(args, report)
            continue
        verified = {}
        if adapter == "pike-count":
            manifest = directory / "inputs.json"
            recipes = [{"family": plan["family"], "bytes": plan["bytes"], "regime": plan["regime"]}
                       for _, _, plan in group]
            save(manifest, recipes)
            try:
                generator, generated = guard.build(
                    ["cargo", "build", "--locked", "--release", "--manifest-path",
                     str(package / "Cargo.toml"), "--bin", "plans"],
                    env, directory / "generator", "plans", {"inputs": recipes})
            except NativeBuildFailure as error:
                for row, _, _ in group:
                    row.update(status="compile_failure", reason=str(error))
                checkpoint(args, report)
                continue
            guard.verify_binary(generated)
            output = subprocess.check_output([str(generator), str(manifest)], cwd=ROOT, env=env)
            guard.verify_binary(generated)
            guard.assert_frozen()
            for line in output.splitlines():
                value = json.loads(line)
                verified[(value["family"], value["bytes"], value["regime"])] = value
        for row, original, plan in group:
            work = directory / sha(row["id"].encode())
            work.mkdir(parents=True, exist_ok=True)
            recipe = original.get("input_recipe")
            if recipe is None:
                recipe = registry["inputs"].get(original.get("input_recipe_ref"))
            if adapter == "p12":
                data = p12_replay.materialize(plan["case"], plan["length"], plan["density"])
                env.update(P12_LENGTH=str(plan["length"]), P12_REGIME=plan["density"])
                selection = "*::" + plan["variant"]
                reference_selection = "*::reference"
                if plan["case"]["pcre"]:
                    row.update(status="unsupported_reference",
                               reason="native PCRE backreference has no regex crate oracle")
                    checkpoint(args, report)
                    continue
            elif adapter == "pike-count":
                value = verified[(plan["family"], plan["bytes"], plan["regime"])]
                data = value["text"].encode()
                if value["pattern"] != original["pattern"]:
                    raise ValueError("original Pike materializer pattern differs")
                batch = work / "batch.json"
                save(batch, [{"family": plan["family"], "bytes": plan["bytes"], "regime": plan["regime"]}])
                env["PIKE_BATCH"] = str(batch)
                variant = {"selected": "native_selected", "nfa": "native_nfa", "cps": "native_cps",
                           "requested-cps": "native_cps", "count-cps": "count_cps"}[plan["variant"]]
                selection = f"*::{variant}::slot0"
                reference_selection = "*::native_reference::slot0"
            else:
                data = materialize(recipe)
                env.update(PIKE_SUITE=plan["suite"], PIKE_CASE=plan["case"],
                           PIKE_INPUT=str(work / "native-input.txt"))
                selection, reference_selection = "*::selected", "*::reference"
            if len(data) != original["input_bytes"] or sha(data) != original["input_sha256"]:
                raise ValueError("original native materializer input differs from canonical cell")
            if recipe is not None and recipe["kind"] != "native_p12_materialize" and materialize(recipe) != data:
                raise ValueError("native materializer and exported recipe differ")
            profiles, parity, failure = {}, [], None
            for engine, selected in (("regexity", selection), ("reference", reference_selection)):
                record, evidence, failure = collect_region(
                    guard, binary, executable, env, work, selected, engine)
                if failure:
                    break
                profiles[engine] = record
                parity.extend(evidence)
                if adapter == "pike-existing" and (work / "native-input.txt").read_bytes() != data:
                    raise ValueError("native runtime wrote a different canonical input")
            if failure:
                row.update(failure)
            elif not parity:
                row.update(status="collection_failure", reason="native setup lacks oracle parity proof")
            else:
                paired(row, plan, guard, executable, profiles, sorted(set(parity)))
            guard.assert_frozen()
            checkpoint(args, report)
