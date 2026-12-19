"""Print absolute files eligible for offline rule recovery, one per line.

Run with Python 3.11+, workspace root and fresh Clippy target directory.
Optional third argument selects use_self (default) or uninlined_format_args.
Batch mode: --batch ROOT TARGET [ROOT TARGET ...] emits a JSON array
in input order, with one rule-to-paths map per workspace.
Use the scan's environment. Intersect with existing reachability, item and
lint checks before inserting a candidate. Never filter incumbent hits.
"""
import argparse
from functools import cache
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib


FLOORS = {"use_self": (1, 37), "uninlined_format_args": (1, 58)}


def version(value):
    if isinstance(value, str) and re.fullmatch(r"[0-9]+\.[0-9]+(?:\.[0-9]+)?", value):
        return tuple(map(int, value.split(".")[:2]))
    return None


def effective_version(package):
    manifest = Path(package["manifest_path"]).parent
    start = Path(os.environ.get("CLIPPY_CONF_DIR", manifest))
    if not start.is_absolute():
        return None
    try:
        start = start.resolve(strict=True)
        if not start.is_dir():
            return None
        for directory in (start, *start.parents):
            configs = []
            for name in (".clippy.toml", "clippy.toml"):
                path = directory / name
                try:
                    configs.append(tomllib.loads(path.read_text(encoding="utf-8")))
                except FileNotFoundError:
                    continue
            if len(configs) > 1:
                return None
            if configs:
                if "msrv" in configs[0]:
                    return version(configs[0]["msrv"])
                break
    except (OSError, ValueError, RuntimeError):
        return None
    return version(package.get("rust_version"))


def resolve_rules(metadata, target):
    # Bound path canonicalization to this snapshot, including repeated
    # prerequisites from multiple Cargo targets.
    @cache
    def canonical(path):
        return path.resolve()

    root = Path(metadata["workspace_root"]).resolve()
    members = set(metadata["workspace_members"])
    targets = {}
    policies = {}
    for package in metadata["packages"]:
        key = package["id"]
        if key in members:
            policies[key] = effective_version(package)
            for item in package["targets"]:
                targets.setdefault(Path(item["src_path"]).resolve(), set()).add(key)

    result = {rule: [] for rule in FLOORS}
    # Only a unique member above a floor can authorize a file. Keep all
    # owners in mixed workspaces, including those with unknown versions.
    minimum = min(FLOORS.values())
    if not any(v is not None and v >= minimum for v in policies.values()):
        return result

    owners = {}
    debug = target / "debug"
    # Cargo 1.100.1 also emits build/<package>/<hash>/out/<target>.d.
    # Merge owners across layouts before deciding whether a source is shared.
    for pattern in ("deps/*.d", "examples/*.d", "build/*/*.d", "build/*/*/out/*.d"):
        for dep in debug.glob(pattern):
            # rustc emits one empty make rule per prerequisite. Match the
            # compilation root to a Cargo target, never the nearest manifest.
            lines = dep.read_text(encoding="utf-8").splitlines()
            paths = [canonical(root / line[:-1]) for line in lines if line.endswith(".rs:")]
            if not paths:
                continue
            ids = targets.get(paths[0], {None})
            for path in paths:
                if path.is_relative_to(root):
                    owners.setdefault(path, set()).update(ids)
    for path, ids in sorted(owners.items()):
        if len(ids) != 1:
            continue
        msrv = policies.get(next(iter(ids)))
        if msrv is None:
            continue
        name = str(path)
        if "\n" in name or "\r" in name:
            continue
        for rule, floor in FLOORS.items():
            if msrv >= floor:
                result[rule].append(name)
    return result


def metadata_for(root):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version=1"],
        cwd=root, timeout=60))
    if Path(metadata["workspace_root"]).resolve() != root.resolve():
        raise ValueError("run from the scanned workspace root")
    return metadata


def batch(pairs):
    # Parallelize only Cargo subprocess waits. File resolution is local
    # to each workspace and shared between rules.
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=min(4, len(pairs))) as pool:
        metadata = pool.map(metadata_for, (root for root, _ in pairs))
        return [resolve_rules(data, target)
                for data, (_, target) in zip(metadata, pairs, strict=True)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--batch", action="store_true")
    parser.add_argument("inputs", nargs="+", metavar="ARG")
    args = parser.parse_args()
    inputs = args.inputs
    if args.batch:
        if len(inputs) % 2:
            parser.error("expected workspace root and target pairs")
        paths = iter(map(Path, inputs))
        print(json.dumps(batch(list(zip(paths, paths)))))
        return
    if len(inputs) not in (2, 3):
        parser.error("expected ROOT TARGET [RULE]")
    rule = inputs[2] if len(inputs) == 3 else "use_self"
    if rule not in FLOORS:
        parser.error(f"unknown rule {rule}")
    for path in resolve_rules(metadata_for(Path(inputs[0])), Path(inputs[1]))[rule]:
        print(path)


if __name__ == "__main__":
    main()
