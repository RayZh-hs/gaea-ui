#!/usr/bin/env python3
"""Read Gaea .terrain JSON examples and emit schema facts, never target code.

Usage: python scripts/inspect-gaea.py /path/to/extracted/Examples > schema.json
Only Python's standard library is required. Input files are never modified.
The output contains identities, field/port names and counts, not saved terrain
parameter values, geometry, proprietary code, or redistributed example files.
"""

from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import sys


COMMON_NODE_KEYS = {
    "Id", "Name", "Version", "Position", "Ports", "Modifiers", "Metadata",
    "GraphIndex", "Group", "IsExpanded", "IsLocked", "NodeSize", "State",
    "StateOverride", "ExportState", "SaveDefinition", "SaveDefinitions",
    "RenderIntentOverride", "IgnoreUnderlay", "Thumbprint", "CanMask",
    "Gizmos", "Purge", "LastError", "IsHD", "IconText",
}


def field_names(value: object) -> list[str]:
    if not isinstance(value, dict):
        return []
    return sorted(key for key in value if not key.startswith("$"))


def parse_document(raw: bytes) -> tuple[dict, int]:
    text = raw.decode("utf-8-sig")
    try:
        return json.loads(text), 0
    except json.JSONDecodeError:
        # A shipped example contains trailing commas accepted by Newtonsoft.
        # Remove only commas outside string literals before a closing bracket.
        chars = list(text)
        quoted = False
        escaped = False
        removed = 0
        for index, char in enumerate(text):
            if quoted:
                if escaped:
                    escaped = False
                elif char == "\\":
                    escaped = True
                elif char == '"':
                    quoted = False
            elif char == '"':
                quoted = True
            elif char == ",":
                end = index + 1
                while end < len(text) and text[end].isspace():
                    end += 1
                if end < len(text) and text[end] in "}]":
                    chars[index] = " "
                    removed += 1
        return json.loads("".join(chars)), removed


def reference_index(value: object, result: dict[str, dict]) -> None:
    if isinstance(value, dict):
        if "$id" in value:
            result[str(value["$id"])] = value
        for child in value.values():
            reference_index(child, result)
    elif isinstance(value, list):
        for child in value:
            reference_index(child, result)


def resolve(value: object, refs: dict[str, dict]) -> object:
    seen = set()
    while isinstance(value, dict) and "$ref" in value:
        key = str(value["$ref"])
        if key in seen or key not in refs:
            return None
        seen.add(key)
        value = refs[key]
    return value


def values(value: object, refs: dict[str, dict]) -> list:
    value = resolve(value, refs)
    if isinstance(value, list):
        return value
    if isinstance(value, dict):
        wrapped = value.get("$values")
        if isinstance(wrapped, list):
            return wrapped
        return [child for key, child in value.items() if not key.startswith("$")]
    return []


def inspect_files(paths: list[Path]) -> dict:
    node_types: dict[str, dict] = defaultdict(
        lambda: {"instances": 0, "parameter_keys": set(), "ports": set(), "modifier_types": set()}
    )
    structures: dict[str, set] = defaultdict(set)
    flags: Counter = Counter()
    files = []
    errors = []
    totals: Counter = Counter()

    for path in paths:
        try:
            raw = path.read_bytes()
            document, trailing_commas = parse_document(raw)
            if not isinstance(document, dict):
                raise ValueError("JSON root must be an object")
            refs: dict[str, dict] = {}
            reference_index(document, refs)
            structures["project"].update(field_names(document))
            counts: Counter = Counter()
            for asset_value in values(document.get("Assets"), refs):
                asset = resolve(asset_value, refs)
                if not isinstance(asset, dict):
                    continue
                terrain = resolve(asset.get("Terrain"), refs)
                if not isinstance(terrain, dict) or "Nodes" not in terrain:
                    continue
                counts["terrains"] += 1
                structures["asset"].update(field_names(asset))
                structures["terrain"].update(field_names(terrain))
                for label, source in [("build_definition", asset.get("BuildDefinition")),
                                      ("state", asset.get("State"))]:
                    structures[label].update(field_names(resolve(source, refs)))
                nodes = [resolve(value, refs) for value in values(terrain.get("Nodes"), refs)]
                nodes = [node for node in nodes if isinstance(node, dict)]
                node_ids = {str(node.get("Id")) for node in nodes}
                for node in nodes:
                    counts["nodes"] += 1
                    name = str(node.get("$type", "<undeclared>"))
                    record = node_types[name]
                    record["instances"] += 1
                    record["parameter_keys"].update(set(field_names(node)) - COMMON_NODE_KEYS)
                    for modifier_value in values(node.get("Modifiers"), refs):
                        modifier = resolve(modifier_value, refs)
                        if isinstance(modifier, dict):
                            record["modifier_types"].add(str(modifier.get("$type", "<undeclared>")))
                            counts["modifiers"] += 1
                    for port_value in values(node.get("Ports"), refs):
                        port = resolve(port_value, refs)
                        if not isinstance(port, dict):
                            continue
                        counts["ports"] += 1
                        structures["port"].update(field_names(port))
                        port_name = str(port.get("Name", ""))
                        port_type = str(port.get("Type", ""))
                        record["ports"].add((port_name, port_type))
                        flags[port_type] += 1
                        connection = resolve(port.get("Record"), refs)
                        if isinstance(connection, dict) and "From" in connection and "To" in connection:
                            counts["connection_records"] += 1
                            structures["connection_record"].update(field_names(connection))
                            if str(connection["From"]) not in node_ids or str(connection["To"]) not in node_ids:
                                counts["records_with_missing_node_endpoint"] += 1
                    for label in ["Position", "Metadata"]:
                        structures["node_" + label.lower()].update(field_names(resolve(node.get(label), refs)))
                for label, key in [("graph_tab", "GraphTabs"), ("group", "Groups"), ("note", "Notes")]:
                    entries = [resolve(value, refs) for value in values(terrain.get(key), refs)]
                    counts[key.lower()] += len(entries)
                    for entry in entries:
                        structures[label].update(field_names(entry))
            totals.update(counts)
            files.append({"file": path.name, "sha256": hashlib.sha256(raw).hexdigest(),
                          "byte_length": len(raw), "ignored_trailing_commas": trailing_commas,
                          "counts": dict(sorted(counts.items()))})
        except (OSError, UnicodeError, ValueError, RecursionError) as exc:
            errors.append({"file": str(path), "error": str(exc)})

    serialized_types = {}
    for name, record in sorted(node_types.items()):
        serialized_types[name] = {
            "instances": record["instances"],
            "parameter_keys": sorted(record["parameter_keys"]),
            "ports": [{"name": name, "flags": flags} for name, flags in sorted(record["ports"])],
            "modifier_types": sorted(record["modifier_types"]),
        }
    return {
        "format": "gaea-example-schema-facts-v1",
        "scope": "Literal saved fields from the supplied files; no default values, complete node catalog, or runtime behavior inferred.",
        "totals": {"files": len(files), "node_types": len(node_types), **dict(sorted(totals.items()))},
        "structures": {key: sorted(value) for key, value in sorted(structures.items())},
        "port_flag_spellings": dict(sorted(flags.items())),
        "node_types": serialized_types,
        "files": files,
        "errors": errors,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", type=Path, help="A .terrain JSON file or an extracted examples directory")
    args = parser.parse_args()
    if args.target.is_dir():
        paths = sorted(args.target.rglob("*.terrain"))
    elif args.target.is_file():
        paths = [args.target]
    else:
        parser.error("target does not exist")
    if not paths:
        parser.error("target contains no .terrain files")
    result = inspect_files(paths)
    json.dump(result, sys.stdout, indent=2, ensure_ascii=False)
    sys.stdout.write("\n")
    return 1 if result["errors"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
