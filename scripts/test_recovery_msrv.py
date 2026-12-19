"""Offline Cargo workspace integration test for the Issue 289 probe."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class RecoveryPolicy(unittest.TestCase):
    def test_no_eligible_owner_skips_dep_info(self):
        from recovery_msrv import resolve_rules
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            packages = [{"id": name, "manifest_path": str(root / "Cargo.toml"),
                         "rust_version": version, "targets": []}
                        for name, version in [("unknown", None), ("old", "1.36")]]
            metadata = {"workspace_root": tmp, "workspace_members": ["unknown", "old"],
                        "packages": packages}
            (root / "clippy.toml").write_text("", encoding="utf-8")
            from unittest.mock import patch
            with patch.dict(os.environ, CLIPPY_CONF_DIR=tmp):
                # A target that cannot be traversed proves the early exit.
                self.assertEqual(resolve_rules(metadata, None),
                                 {"use_self": [], "uninlined_format_args": []})

    def test_nested_cargo_output_preserves_owner_checks(self):
        from recovery_msrv import resolve_rules
        from unittest.mock import patch

        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, CLIPPY_CONF_DIR=tmp):
            root = Path(tmp).resolve()
            (root / "clippy.toml").write_text("", encoding="utf-8")
            packages = [
                {"id": name, "rust_version": version, "manifest_path": str(root / name / "Cargo.toml"),
                 "targets": [{"src_path": str(root / name / "lib.rs")}]}
                for name, version in [("modern", "1.58"), ("old", "1.36")]
            ]
            metadata = {"workspace_root": str(root), "workspace_members": ["modern", "old"],
                        "packages": packages}
            target = root / "target"
            debug = target / "debug"
            nested = debug / "build/modern/ce371a75ed92ccef/out"
            nested.mkdir(parents=True)
            (nested / "modern.d").write_text(
                "modern/lib.rs:\nmodern/only.rs:\nshared.rs:\n", encoding="utf-8")
            (debug / "deps").mkdir()
            (debug / "deps/old.d").write_text("old/lib.rs:\nshared.rs:\n", encoding="utf-8")
            allowed = [str(root / "modern/lib.rs"), str(root / "modern/only.rs")]
            self.assertEqual(resolve_rules(metadata, target),
                             {"use_self": allowed, "uninlined_format_args": allowed})

    def test_package_policy(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            env = os.environ.copy()
            env.pop("CLIPPY_CONF_DIR", None)
            (root / "Cargo.toml").write_text(
                '[workspace]\nmembers=["modern","old","unknown"]\n'
                '[workspace.package]\nrust-version="1.37"\n', encoding="utf-8")
            (root / "shared.rs").write_text("pub struct Shared;", encoding="utf-8")
            for name, policy in [("modern", "rust-version.workspace=true"),
                                 ("old", 'rust-version="1.36"'), ("unknown", "")]:
                package = root / name
                (package / "src").mkdir(parents=True)
                (package / "Cargo.toml").write_text(
                    f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2018"\n{policy}\n',
                    encoding="utf-8")
                (package / "src/lib.rs").write_text(
                    '#[path="../../shared.rs"] pub mod shared;', encoding="utf-8")
            subprocess.run(["cargo", "clippy", "--offline", "--workspace", "--all-targets",
                            "--target-dir", "out"], cwd=root, env=env, check=True, timeout=90)

            def check(*names, rule=None):
                result = subprocess.check_output(
                    [sys.executable, Path(__file__).resolve().with_name("recovery_msrv.py"),
                     root, root / "out", *([rule] if rule else [])], env=env, text=True, encoding="utf-8", timeout=90)
                self.assertEqual(set(result.splitlines()),
                                 {str(root / name / "src/lib.rs") for name in names})

            check("modern")
            helper = Path(__file__).resolve().with_name("recovery_msrv.py")
            command = [sys.executable, helper, "--batch", root, root / "out"]
            other = root / "other"
            other.mkdir()
            (other / "Cargo.toml").write_text(
                '[workspace]\n[package]\nname="other"\nversion="0.1.0"\n'
                'edition="2021"\nrust-version="1.58"\n', encoding="utf-8")
            (other / "src").mkdir()
            source = other / "src/lib.rs"
            source.write_text("pub mod nested;", encoding="utf-8")
            module = source.with_name("nested.rs")
            module.write_text("pub mod inner;", encoding="utf-8")
            inner = source.parent / "nested/inner.rs"
            inner.parent.mkdir()
            inner.write_text("pub struct Other;", encoding="utf-8")
            # Path order puts nested/inner.rs before nested.rs.
            expected = list(map(str, [source, inner, module]))
            subprocess.run(["cargo", "clippy", "--offline", "--target-dir", "out"],
                           cwd=other, env=env, check=True, timeout=90)
            rows = json.loads(subprocess.check_output(
                [*command, other, other / "out"], env=env, timeout=90))
            self.assertEqual(rows, [
                {"use_self": [str(root / "modern/src/lib.rs")],
                 "uninlined_format_args": []},
                {"use_self": expected, "uninlined_format_args": expected},
            ])
            for bad in ([other], [root / "missing", root / "out"]):
                proc = subprocess.run([*command, *bad], env=env,
                                      capture_output=True, timeout=90)
                self.assertNotEqual(proc.returncode, 0)
                self.assertEqual(proc.stdout, b"")
            (root / "clippy.toml").write_text('msrv="1.36"', encoding="utf-8")
            check()
            (root / "old/.clippy.toml").write_text('msrv="1.37"', encoding="utf-8")
            check("old")
            (root / "old/clippy.toml").write_text('msrv="1.99"', encoding="utf-8")
            check()
            env["CLIPPY_CONF_DIR"] = str(root / "modern")
            (root / "modern/clippy.toml").write_text('msrv="1.37"', encoding="utf-8")
            check("modern", "old", "unknown")
            config = root / "modern/clippy.toml"
            config.write_text('msrv="1.57"', encoding="utf-8")
            check(rule="uninlined_format_args")
            check("modern", "old", "unknown", rule="use_self")
            config.write_text('msrv="1.58"', encoding="utf-8")
            check("modern", "old", "unknown", rule="uninlined_format_args")
            config.write_text('msrv="bad"', encoding="utf-8")
            check()


if __name__ == "__main__":
    unittest.main()
