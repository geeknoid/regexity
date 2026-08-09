"""Coarse syntactic AST screening conservatively joined with semantic HIR."""

import collections
import hashlib
import json
from pathlib import Path
import re
import sqlite3
import tempfile

import parsed_families


SCHEMA = "rust-ast-coarse-tree-v1"
UNION_SCHEMA = "rust-ast-hir-coarse-union-v1"
PROVENANCE = {
    "kind": "provenance",
    "schema": SCHEMA,
    "parser": "regex-syntax",
    "parser_version": "0.8.11",
    "parser_configuration": (
        "ast::parse::Parser::new defaults; semantic Parser::new defaults; UTF-8, Unicode"
    ),
}


def valid_flags(value, allow_empty):
    if not value:
        return allow_empty
    entries = value.split(",")
    if any(re.fullmatch(r"[0-6]:(?:true|false)", entry) is None for entry in entries):
        return False
    numbers = [int(entry[0]) for entry in entries]
    return numbers == sorted(set(numbers))


def canonical(label, children):
    if label in {"concat", "alternation"}:
        flattened = []
        for child in children:
            if child[0] == label:
                flattened.extend(child[1])
            elif label != "concat" or child[0] != "empty":
                flattened.append(child)
        children = tuple(flattened)
        if not children:
            return "empty", ()
        if len(children) == 1:
            return children[0]
    return label, children


def freeze(tree, depth=0):
    if depth > 250:
        raise ValueError("parsed-AST family tree exceeds depth budget")
    if not isinstance(tree, list) or len(tree) != 2:
        raise ValueError("invalid parsed-AST family tree")
    label, children = tree
    if not isinstance(label, str) or not isinstance(children, list):
        raise ValueError("invalid parsed-AST family node")
    leaves = {"empty", "dot", "literal:ascii", "literal:unicode"}
    leaves.update(f"assertion:{number}" for number in range(12))
    leaves.update(
        f"{kind}:{negated}"
        for kind in ("unicode-class", "bracketed-class")
        for negated in ("true", "false")
    )
    leaves.update(
        f"perl-class:{number}:{negated}"
        for number in range(3) for negated in ("true", "false")
    )
    unary = {"capture"}
    unary.update(
        f"repeat:{nullable}:{finite}:{greedy}"
        for nullable in ("true", "false")
        for finite in ("true", "false")
        for greedy in ("true", "false")
    )
    if label.startswith("flags:") and valid_flags(label[6:], False):
        leaves.add(label)
    if label.startswith("scope:") and valid_flags(label[6:], True):
        unary.add(label)
    if (
        label in leaves and children
        or label in unary and len(children) != 1
        or label in {"concat", "alternation"} and len(children) < 2
        or label not in leaves | unary | {"concat", "alternation"}
    ):
        raise ValueError(f"invalid parsed-AST family label or arity: {label}")
    return canonical(label, tuple(freeze(child, depth + 1) for child in children))


def digest(tree, originals):
    known = originals.get(tree)
    if known is not None:
        return known
    encoded = json.dumps(
        [tree[0], [digest(child, originals).hex() for child in tree[1]]],
        separators=(",", ":"),
    ).encode()
    return hashlib.sha256(SCHEMA.encode() + b"\0" + encoded).digest()


def remember(tree, originals):
    if tree in originals:
        return
    for child in tree[1]:
        remember(child, originals)
    originals[tree] = digest(tree, originals)


def edits(tree):
    label, children = tree
    yield "hole", ("*", children)
    if len(children) == 1:
        yield "edge", children[0]
    if label in {"concat", "alternation"}:
        replacement = "alternation" if label == "concat" else "concat"
        yield "edge", canonical(replacement, children)
        for offset in range(len(children)):
            yield "edge", canonical(label, children[:offset] + children[offset + 1:])
    for offset, child in enumerate(children):
        for kind, changed in edits(child):
            yield kind, canonical(label, children[:offset] + (changed,) + children[offset + 1:])


def group(trees):
    originals = {}
    family = {}
    for index, tree in trees.items():
        remember(tree, originals)
        family[index] = digest(tree, originals)
    unique = {family[index]: tree for index, tree in trees.items()}
    parent = {key: key for key in unique}

    def root(key):
        while parent[key] != key:
            parent[key] = parent[parent[key]]
            key = parent[key]
        return key

    def union(left, right):
        a, b = root(left), root(right)
        parent[max(a, b)] = min(a, b)

    with tempfile.TemporaryDirectory(prefix="regexity-ast-families-") as directory:
        connection = sqlite3.connect(Path(directory) / "holes.sqlite")
        try:
            connection.execute("PRAGMA cache_size=-8192")
            connection.execute(
                "CREATE TABLE holes (signature BLOB, family BLOB, "
                "PRIMARY KEY(signature, family)) WITHOUT ROWID"
            )
            for key, tree in unique.items():
                seen = {"hole": set(), "edge": set()}
                for kind, changed in edits(tree):
                    signature = digest(changed, originals)
                    if signature in seen[kind]:
                        continue
                    seen[kind].add(signature)
                    if kind == "hole":
                        connection.execute("INSERT INTO holes VALUES (?,?)", (signature, key))
                    elif signature in unique:
                        union(key, signature)
                connection.commit()
            previous = owner = None
            for hole, key in connection.execute(
                "SELECT signature, family FROM holes ORDER BY signature, family"
            ):
                if hole == previous:
                    union(owner, key)
                else:
                    previous, owner = hole, key
        finally:
            connection.close()
    return (
        {index: key.hex() for index, key in family.items()},
        {index: root(key).hex() for index, key in family.items()},
    )


def combined_components(ast_family, ast_component, hir):
    parent = {index: index for index in ast_family}

    def root(key):
        while parent[key] != key:
            parent[key] = parent[parent[key]]
            key = parent[key]
        return key

    def union(left, right):
        a, b = root(left), root(right)
        parent[max(a, b)] = min(a, b)

    for values in [ast_component, {
        index: row["shape_component"] for index, row in hir.items()
        if row["shape_component"]
    }]:
        owner = {}
        for index, component in values.items():
            if index not in parent:
                raise ValueError(f"HIR-parsed case {index} lacks a syntactic AST")
            if component in owner:
                union(index, owner[component])
            else:
                owner[component] = index
    minimum_family = {}
    for index, ast_shape in ast_family.items():
        key = root(index)
        candidates = [b"ast\0" + bytes.fromhex(ast_shape)]
        if hir[index]["shape"]:
            candidates.append(b"hir\0" + bytes.fromhex(hir[index]["shape"]))
        minimum_family[key] = min(minimum_family.get(key, min(candidates)), *candidates)
    identities = {
        key: hashlib.sha256(UNION_SCHEMA.encode() + b"\0" + value).hexdigest()
        for key, value in minimum_family.items()
    }
    return {index: identities[root(index)] for index in parent}


def load(path, hir_path, corpus, source_family, held_sources):
    hir, hir_metadata = parsed_families.load(hir_path, corpus, source_family, held_sources)
    raw = path.read_bytes()
    records = [json.loads(line) for line in raw.splitlines() if line.strip()]
    if not records or records[0] != PROVENANCE:
        raise ValueError("unsupported parsed-AST family provenance")
    if len(records) != len(corpus) + 1:
        raise ValueError("incomplete parsed-AST family corpus")
    trees, by_index = {}, {}
    for row in records[1:]:
        index = row.get("index")
        if type(index) is not int or not 0 <= index < len(corpus) or index in by_index:
            raise ValueError(f"duplicate or invalid parsed-AST family index {index}")
        if row.get("kind") != "family" or row.get("expression") != corpus[index]["expression"]:
            raise ValueError(f"parsed-AST family corpus changed at index {index}")
        status = row.get("status")
        if status in {"parsed", "semantic_failure"}:
            trees[index] = freeze(row["tree"])
        elif status != "parse_failure" or "tree" in row:
            raise ValueError(f"invalid parsed-AST family outcome at index {index}")
        if status != "parsed":
            if not isinstance(row.get("error"), str) or not row["error"]:
                raise ValueError(f"missing parsed-AST failure at index {index}")
        elif "error" in row:
            raise ValueError(f"unexpected parsed-AST failure at index {index}")
        if (status == "parsed") != (hir[index]["shape_parse_status"] == "parsed"):
            raise ValueError(f"AST/semantic HIR acceptance mismatch at index {index}")
        by_index[index] = row
    ast_family, ast_component = group(trees)
    component = combined_components(ast_family, ast_component, hir)
    held_indexes = {
        index for index, row in enumerate(corpus)
        if source_family(row["url"]) in held_sources
    }
    held_components = {component[index] for index in held_indexes if index in component}
    output = {}
    for index in range(len(corpus)):
        status = by_index[index]["status"]
        family = hashlib.sha256(
            UNION_SCHEMA.encode() + b"\0" +
            ast_family[index].encode() + b"\0" + hir[index]["shape"].encode()
        ).hexdigest() if index in ast_family else ""
        output[index] = {
            "shape": family,
            "shape_component": component.get(index, ""),
            "shape_schema": UNION_SCHEMA,
            "shape_parse_status": status,
            "shape_parse_error": by_index[index].get("error", ""),
            "partition": (
                "holdout" if index in held_indexes else
                status if status != "parsed" else
                "quarantine" if component[index] in held_components else "train"
            ),
        }
    metadata = {
        "provenance": PROVENANCE,
        "semantic_hir": hir_metadata,
        "schema": UNION_SCHEMA,
        "artifact_sha256": hashlib.sha256(raw).hexdigest(),
        "corpus_sha256": hashlib.sha256(
            json.dumps(corpus, sort_keys=True, separators=(",", ":")).encode()
        ).hexdigest(),
        "ast_families": len(set(ast_family.values())),
        "ast_components": len(set(ast_component.values())),
        "families": len({row["shape"] for row in output.values() if row["shape"]}),
        "components": len(set(component.values())),
        "parse_statuses": dict(collections.Counter(
            row["shape_parse_status"] for row in output.values()
        )),
        "partitions": dict(collections.Counter(row["partition"] for row in output.values())),
        "neighbor_relation": (
            "transitive union of semantic HIR and coarse syntactic AST graphs; "
            "AST node-label substitution, recanonicalized concat/alternation flips, "
            "subtree deletion and unary unwrapping; insertion is inverse"
        ),
        "holdout_status": "source-selected screening split; not sealed",
    }
    return output, metadata
