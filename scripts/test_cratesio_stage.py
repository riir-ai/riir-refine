"""Offline tests for the release manifest. No Cargo or credentials needed."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().with_name("cratesio_publish.sh")


class StageTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name).resolve()
        self.repo = root / "fixture"
        self.out = root / "stage space"
        self.out.mkdir()
        self.env = {"PATH": str(root) + os.pathsep + os.environ["PATH"],
                    "TMPDIR": str(self.out), "HOME": str(root)}
        cargo = root / "cargo"
        cargo.write_text('#!/bin/sh\ntouch "$HOME/cargo-called"\nexit 99\n', encoding="utf-8")
        cargo.chmod(0o700)
        self.addCleanup(lambda: self.assertFalse((root / "cargo-called").exists()))
        src = self.repo / "src/bin"
        src.mkdir(parents=True)
        (src / "heal.rs").touch()
        (self.repo / "Cargo.lock").touch()
        manifest = self.repo / "Cargo.toml"
        manifest.write_bytes((SCRIPT.parent.parent / manifest.name).read_bytes())
        self.version = next(line for line in manifest.read_text(encoding="utf-8").splitlines()
                            if line.startswith("version = "))

        def git(*args):
            return subprocess.check_output(["git", *args], cwd=self.repo, env=self.env,
                                           encoding="utf-8").strip()

        git("init", "-q")
        git("add", "Cargo.toml", "Cargo.lock", "src/bin/heal.rs")
        git("-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid",
            "-c", "commit.gpgsign=false", "commit", "-qm", "fixture")
        self.rev = git("rev-parse", "--short=12", "HEAD")
        manifest.write_text('[package]\nversion = "9.9.9"\n', encoding="utf-8")

    def stage(self, *args, status=0):
        result = subprocess.run(["sh", str(SCRIPT), "--stage-only", *args], cwd=self.repo,
                                env=self.env, capture_output=True, encoding="utf-8", timeout=30)
        self.assertEqual(result.returncode, status, result.stdout + result.stderr)
        if status:
            self.assertEqual(list(self.out.iterdir()), [])
            return
        self.assertIn("publication skipped", result.stdout)
        path = Path(result.stdout.split("   staging directory: ")[1].splitlines()[0])
        self.assertEqual(path.parent.parent, self.out)
        return path

    def test_independent_stages_use_committed_input(self):
        first = self.stage("--keep-stage")
        second = self.stage("--keep-stage")
        self.assertNotEqual(first, second)
        for path in (first, second):
            self.assertFalse((path / "Cargo.lock").exists())
            marker = (path / "cratesio_lane.stamp").read_text(encoding="utf-8")
            self.assertEqual(marker.strip(), self.rev)
        text = (first / "Cargo.toml").read_text(encoding="utf-8")
        self.assertEqual(text, (second / "Cargo.toml").read_text(encoding="utf-8"))
        self.assertIn(self.version, text.splitlines())
        self.assertIn('katgpt-core = { version = "', text)

    def test_sibling_override(self):
        sibling = self.repo.parent / "katgpt-rs/crates/katgpt-core"
        sibling.mkdir(parents=True)
        path = self.stage("--keep-stage", "--kc-source", "sibling", "--version", "1.2.3")
        text = (path / "Cargo.toml").read_text(encoding="utf-8")
        self.assertIn('version = "1.2.3"', text.splitlines())
        self.assertIn(f'katgpt-core = {{ path = "{sibling}"', text)

    def test_cleanup(self):
        self.stage()
        self.assertEqual(list(self.out.iterdir()), [])

    def test_refusals(self):
        self.stage("--ref", "missing", status=2)
        self.env["CARGO_REFINE_PUBLISH_CONFIRM"] = "yes"
        self.stage(status=2)


if __name__ == "__main__":
    unittest.main()
