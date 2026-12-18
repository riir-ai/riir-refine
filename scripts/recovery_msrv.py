"""Print absolute files eligible for offline use_self recovery, one per line.

Run with Python 3.11+, workspace root and fresh Clippy target directory.
Use the scan's environment. Intersect with existing reachability, item and
lint checks before inserting a candidate. Never filter incumbent hits.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib


def version(value):
    if isinstance(value, str) and re.fullmatch(r"[0-9]+\.[0-9]+(?:\.[0-9]+)?", value):
        return tuple(map(int, value.split(".")[:2]))
    return None


def eligible(package):
    manifest = Path(package["manifest_path"]).parent
    start = Path(os.environ.get("CLIPPY_CONF_DIR", manifest))
    if not start.is_absolute():
        return False
    try:
        start = start.resolve(strict=True)
        if not start.is_dir():
            return False
        for directory in (start, *start.parents):
            configs = []
            for name in (".clippy.toml", "clippy.toml"):
                path = directory / name
                try:
                    configs.append(tomllib.loads(path.read_text(encoding="utf-8")))
                except FileNotFoundError:
                    continue
            if len(configs) > 1:
                return False
            if configs:
                if "msrv" in configs[0]:
                    return (version(configs[0]["msrv"]) or ()) >= (1, 37)
                break
    except (OSError, ValueError, RuntimeError):
        return False
    return (version(package.get("rust_version")) or ()) >= (1, 37)


def allowed(metadata, target):
    root = Path(metadata["workspace_root"]).resolve()
    members = set(metadata["workspace_members"])
    targets = {}
    policies = {}
    for package in metadata["packages"]:
        key = package["id"]
        if key in members:
            policies[key] = eligible(package)
            for item in package["targets"]:
                targets.setdefault(Path(item["src_path"]).resolve(), set()).add(key)

    owners = {}
    debug = target / "debug"
    for pattern in ("deps/*.d", "examples/*.d", "build/*/*.d"):
        for dep in debug.glob(pattern):
            # rustc emits one empty make rule per prerequisite. Match the
            # compilation root to a Cargo target, never the nearest manifest.
            lines = dep.read_text(encoding="utf-8").splitlines()
            paths = [(root / line[:-1]).resolve() for line in lines if line.endswith(".rs:")]
            if not paths:
                continue
            ids = targets.get(paths[0], {None})
            for path in paths:
                if path.is_relative_to(root):
                    owners.setdefault(path, set()).update(ids)
    return {path for path, ids in owners.items()
            if len(ids) == 1 and policies.get(next(iter(ids)), False)}


def main(root, target):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version=1"],
        cwd=root, timeout=60))
    if Path(metadata["workspace_root"]).resolve() != root.resolve():
        raise ValueError("run from the scanned workspace root")
    for path in sorted(allowed(metadata, target)):
        if "\n" not in str(path) and "\r" not in str(path):
            print(path)


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
