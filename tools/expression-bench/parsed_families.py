"""Versioned coarse HIR families with conservative one-edit connectivity."""

import collections
import functools
import hashlib
import json

SCHEMA = "rust-hir-coarse-tree-v1"
PROVENANCE = {
    "kind": "provenance",
    "schema": SCHEMA,
    "parser": "regex-syntax",
    "parser_version": "0.8.11",
    "parser_configuration": "Parser::new defaults; UTF-8, Unicode",
}


def digest(label, children):
    encoded = json.dumps([label, children], separators=(",", ":")).encode()
    return hashlib.sha256(SCHEMA.encode() + b"\0" + encoded).hexdigest()


def freeze(tree, depth=0):
    if depth > 250:
        raise ValueError("parsed-family tree exceeds depth budget")
    if not isinstance(tree, list) or len(tree) != 2:
        raise ValueError("invalid parsed-family tree")
    label, children = tree
    if not isinstance(label, str) or not isinstance(children, list):
        raise ValueError("invalid parsed-family node")
    leaves = {"empty", "literal:ascii", "literal:utf8"}
    leaves.update(f"look:{1 << bit}" for bit in range(18))
    leaves.update(
        f"class:{kind}:{ascii}:{non_ascii}"
        for kind in ("unicode", "bytes")
        for ascii in ("true", "false")
        for non_ascii in ("true", "false")
    )
    unary = {"capture"}
    unary.update(
        f"repeat:{nullable}:{finite}:{greedy}"
        for nullable in ("true", "false")
        for finite in ("true", "false")
        for greedy in ("true", "false")
    )
    if (
        label in leaves and children
        or label in unary and len(children) != 1
        or label in {"concat", "alternation"} and len(children) < 2
        or label not in leaves | unary | {"concat", "alternation"}
    ):
        raise ValueError(f"invalid parsed-family label or arity: {label}")
    return label, tuple(freeze(child, depth + 1) for child in children)


def canonical(label, children):
    if label in {"concat", "alternation"}:
        if not children:
            return "empty", ()
        if len(children) == 1:
            return children[0]
    return label, children


def group(trees, held_indexes):
    @functools.cache
    def identity(tree):
        return digest(tree[0], [identity(child) for child in tree[1]])

    @functools.cache
    def edits(tree):
        label, children = tree
        holes = {digest("*", [identity(child) for child in children])}
        deletions = set()
        if len(children) == 1:
            deletions.add(identity(children[0]))
        if label in {"concat", "alternation"}:
            for offset in range(len(children)):
                deletions.add(identity(canonical(
                    label, children[:offset] + children[offset + 1:]
                )))
        for offset, child in enumerate(children):
            child_holes, child_deletions = edits(child)
            hashes = [identity(value) for value in children]
            for signatures, output in (
                (child_holes, holes), (child_deletions, deletions)
            ):
                for signature in signatures:
                    replaced = hashes[:]
                    replaced[offset] = signature
                    output.add(digest(label, replaced))
        return frozenset(holes), frozenset(deletions)

    family = {index: identity(tree) for index, tree in trees.items()}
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

    hole_owner = {}
    for key, tree in unique.items():
        holes, deletions = edits(tree)
        for signature in holes:
            if signature in hole_owner:
                union(key, hole_owner[signature])
            else:
                hole_owner[signature] = key
        for signature in deletions:
            if signature in unique:
                union(key, signature)
    component = {index: root(key) for index, key in family.items()}
    held_components = {
        component[index] for index in held_indexes if index in component
    }
    return family, component, held_components


def load(path, corpus, source_family, held_sources):
    raw = path.read_bytes()
    records = [json.loads(line) for line in raw.splitlines() if line.strip()]
    if not records or records[0] != PROVENANCE:
        raise ValueError("unsupported parsed-family provenance")
    if len(records) != len(corpus) + 1:
        raise ValueError("incomplete parsed-family corpus")
    trees = {}
    by_index = {}
    for row in records[1:]:
        index = row.get("index")
        if type(index) is not int or not 0 <= index < len(corpus) or index in by_index:
            raise ValueError(f"duplicate or invalid parsed-family index {index}")
        if row.get("kind") != "family" or row.get("expression") != corpus[index]["expression"]:
            raise ValueError(f"parsed-family corpus changed at index {index}")
        if row.get("status") == "parsed":
            trees[index] = freeze(row["tree"])
        elif row.get("status") != "parse_failure" or not isinstance(row.get("error"), str) or not row["error"]:
            raise ValueError(f"invalid parsed-family outcome at index {index}")
        by_index[index] = row
    held_indexes = {
        index for index, row in enumerate(corpus)
        if source_family(row["url"]) in held_sources
    }
    family, component, held_components = group(trees, held_indexes)
    output = {}
    for index in range(len(corpus)):
        partition = (
            "holdout" if index in held_indexes else
            "parse_failure" if index not in trees else
            "quarantine" if component[index] in held_components else "train"
        )
        output[index] = {
            "shape": family.get(index, ""),
            "shape_component": component.get(index, ""),
            "shape_schema": SCHEMA,
            "shape_parse_status": by_index[index]["status"],
            "shape_parse_error": by_index[index].get("error", ""),
            "partition": partition,
        }
    metadata = {
        "provenance": PROVENANCE,
        "artifact_sha256": hashlib.sha256(raw).hexdigest(),
        "corpus_sha256": hashlib.sha256(
            json.dumps(corpus, sort_keys=True, separators=(",", ":")).encode()
        ).hexdigest(),
        "families": len(set(family.values())),
        "components": len(set(component.values())),
        "parse_statuses": dict(collections.Counter(
            row["shape_parse_status"] for row in output.values()
        )),
        "partitions": dict(collections.Counter(
            row["partition"] for row in output.values()
        )),
        "neighbor_relation": (
            "transitive coarse-HIR node-label substitution, subtree deletion "
            "from concat/alternation, and unary unwrapping; insertion is inverse"
        ),
        "holdout_status": "source-selected screening split; not sealed",
    }
    return output, metadata
