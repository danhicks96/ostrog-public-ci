#!/usr/bin/env python3
"""Exercise the Linux rehearsal packager with rewritable stub exports, without Godot or Rust."""

import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import unittest


SOURCE = Path(__file__).resolve().parents[2]
APP = "ostrog-linux-x86_64"
PORTABLE = APP + "-portable"
PACK = b"GDPC" + b"\x00" * 32


@unittest.skipUnless(sys.platform.startswith("linux") and platform.machine() == "x86_64",
                     "Linux x86_64 packaging")
class LinuxPackageTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="ostrog-linux-package-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for path in ("tools", "godot/bin", "docs", "target/release", "releases", "bin"):
            (self.root / path).mkdir(parents=True, exist_ok=True)
        shutil.copy2(SOURCE / "tools/package_linux.sh", self.root / "tools/package_linux.sh")
        shutil.copy2(SOURCE / "tools/check_linux_glibc.py", self.root / "tools/check_linux_glibc.py")
        self.put_executable(
            "bin/readelf",
            """#!/usr/bin/env python3
import os, pathlib, sys
assert sys.argv[1:5] == ['--wide', '--file-header', '--version-info', '--']
name = pathlib.Path(sys.argv[5]).name
assert name in {'ostrog.x86_64', 'libhf_godot.so', 'ostrog-launcher'}
print('ELF Header:')
print('  Class: ELF64')
print('  Machine: Advanced Micro Devices X86-64')
# Defined symbols do not impose an external runtime requirement.
print("Version definition section 'x' contains 1 entry:")
print('  Name: GLIBC_2.99')
print("Version needs section 'y' contains 1 entry:")
glibc = '2.39' if os.environ.get('TOO_NEW') == name else '2.34'
print(f'  Name: GLIBC_{glibc}  Flags: none  Version: 2')
""",
        )
        (self.root / "docs/REFERENCE.md").write_text("Fixture readme\n", encoding="utf-8")
        (self.root / "godot/project.godot").write_text("Fixture project\n", encoding="utf-8")
        for folder in ("editor", "exported", "imported"):
            path = self.root / "godot/.godot" / folder
            path.mkdir(parents=True)
            (path / "cache-marker").write_bytes(b"not a packaged file")
        (self.root / "target/release/libhf_godot.so").write_bytes(b"native bridge\n")
        self.put_executable("target/release/hf-launcher", "#!/bin/sh\nexit 0\n")
        self.put_executable("bin/strip", "#!/bin/sh\nexit 0\n")
        self.put_executable(
            "tools/godot",
            """#!/usr/bin/env python3
import os, pathlib, sys
args = sys.argv[1:]
assert args[:2] == ['--headless', '--path']
assert args[3:5] == ['--export-release', 'Linux']
project = pathlib.Path(args[2])
assert (project / 'project.godot').is_file()
assert (project / 'bin/linux/libhf_godot.so').is_file()
assert not (project / 'bin/windows').exists()
assert not (project / '.godot/editor').exists()
assert not (project / '.godot/exported').exists()
assert (project / '.godot/imported/cache-marker').is_file()
out = pathlib.Path(args[5])
assert out.name == 'ostrog.x86_64'
with open(os.environ['FAKE_EXPORT_LOG'], 'a', encoding='utf-8') as log:
    print(os.environ['FAKE_EXPORT'], file=log)
out.write_bytes(b'linux executable')
out.chmod(0o755)
(out.parent / 'libhf_godot.so').write_bytes(b'native bridge\\n')
pck = out.with_suffix('.pck')
mode = os.environ['FAKE_EXPORT']
if mode != 'missing':
    pck.write_bytes({'empty': b'', 'short': b'GDPC', 'magic': b'xxxx' + bytes(32)}
                    .get(mode, b'GDPC' + bytes(32)))
if mode == 'error':
    print('stub export failed')
    sys.exit(6)
""",
        )
        self.export_log = self.root / "exports.log"
        self.aggregate = {
            name: self.root / "releases" / name
            for name in (APP + ".tar.gz", "ostrog-windows-x64.zip", "SHA256SUMS")
        }
        for name, path in self.aggregate.items():
            path.write_bytes(b"unrelated prior output " + name.encode())

    def put_executable(self, path, text):
        script = self.root / path
        script.write_text(text, encoding="utf-8")
        script.chmod(0o755)

    def package(self, version="1.2.3", mode="valid", output_root=None, glibc=None, too_new=None):
        env = os.environ.copy()
        env.pop("CARGO_TARGET_DIR", None)
        env.pop("OSTROG_LINUX_RELEASE_ROOT", None)
        env.pop("OSTROG_LINUX_GLIBC_MAX", None)
        env.pop("TOO_NEW", None)
        if glibc is not None:
            env["OSTROG_LINUX_GLIBC_MAX"] = glibc
        if too_new is not None:
            env["TOO_NEW"] = too_new
        if output_root is not None:
            env["OSTROG_LINUX_RELEASE_ROOT"] = str(output_root)
        env["PATH"] = str(self.root / "bin") + os.pathsep + env["PATH"]
        env["FAKE_EXPORT"] = mode
        env["FAKE_EXPORT_LOG"] = str(self.export_log)
        env["OSTROG_MANIFEST_URL"] = "https://releases.example/stable/windows-x64.json"
        return subprocess.run(
            ["bash", "tools/package_linux.sh", version], cwd=self.root, env=env,
            capture_output=True, text=True, timeout=15,
        )

    def expect_success(self, result):
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("PACKAGE LINUX OK", result.stdout)

    def assert_aggregate_untouched(self):
        for name, path in self.aggregate.items():
            self.assertEqual(path.read_bytes(), b"unrelated prior output " + name.encode())

    def test_native_inputs_produce_both_existing_linux_layouts_and_only_linux_sums(self):
        self.expect_success(self.package())
        out = self.root / "releases/linux/1.2.3"
        archives = {APP + ".tar.gz", PORTABLE + ".tar.gz"}
        self.assertEqual({p.name for p in out.iterdir()}, archives | {"SHA256SUMS"})
        sums = dict(line.split()[::-1] for line in (out / "SHA256SUMS").read_text().splitlines())
        self.assertEqual(set(sums), archives)
        for archive in archives:
            self.assertEqual(hashlib.sha256((out / archive).read_bytes()).hexdigest(), sums[archive])
        with tarfile.open(out / (APP + ".tar.gz")) as archive:
            home = APP + "/"
            self.assertEqual(archive.extractfile(home + "ostrog.pck").read(), PACK)
            self.assertTrue(archive.getmember(home + "ostrog.x86_64").mode & 0o111)
            self.assertEqual(archive.extractfile(home + "VERSION").read(), b"1.2.3\n")
            self.assertTrue(archive.getmember(home + "libhf_godot.so").isfile())
            self.assertTrue(archive.getmember(home + "README.md").isfile())
        with tarfile.open(out / (PORTABLE + ".tar.gz")) as archive:
            home = PORTABLE + "/"
            self.assertEqual(archive.extractfile(home + "app/ostrog.pck").read(), PACK)
            self.assertTrue(archive.getmember(home + "ostrog-launcher").mode & 0o111)
            self.assertTrue(archive.getmember(home + "data/.keep").isfile())
            config = tomllib.loads(archive.extractfile(home + "launcher.toml").read().decode())
            self.assertEqual(
                [config["application_dir"], config["user_data_dir"], config["executable"]],
                ["app", "data", "ostrog.x86_64"],
            )
            self.assertFalse(config["check_enabled"])
            self.assertEqual(config["manifest_url"], "")
            self.assertEqual(config["current_version"], "1.2.3")
        self.assertEqual(self.export_log.read_text(), "valid\n")
        self.assertFalse((self.root / "godot/bin/linux").exists())
        self.assertFalse((self.root / "target/x86_64-pc-windows-msvc").exists())
        self.assert_aggregate_untouched()

    def test_bad_exports_leave_the_last_linux_version_and_aggregate_outputs_unchanged(self):
        self.expect_success(self.package())
        linux = self.root / "releases/linux"
        prior = {p.name: p.read_bytes() for p in (linux / "1.2.3").iterdir()}
        cases = {"missing": "missing or empty", "empty": "missing or empty",
                 "short": "too short", "magic": "GDPC", "error": "stub export failed"}
        for i, (mode, diagnosis) in enumerate(cases.items()):
            with self.subTest(mode=mode):
                failed = self.package(f"2.0.{i}", mode)
                self.assertNotEqual(failed.returncode, 0, failed.stdout + failed.stderr)
                self.assertIn(diagnosis, failed.stderr)
                self.assertEqual([p.name for p in linux.iterdir()], ["1.2.3"])
                self.assertEqual({p.name: p.read_bytes() for p in (linux / "1.2.3").iterdir()}, prior)
                self.assert_aggregate_untouched()
        repeat = self.package()
        self.assertNotEqual(repeat.returncode, 0)
        self.assertIn("already exists", repeat.stderr)
        self.assertEqual(self.export_log.read_text().splitlines(), ["valid", *cases])

    def test_glibc_ceiling_applies_to_all_three_runtime_files(self):
        compatible = self.package(glibc="2.35")
        self.expect_success(compatible)
        self.assertIn("ceiling 2.35", compatible.stdout)
        linux = self.root / "releases/linux"
        before = {p.name: p.read_bytes() for p in (linux / "1.2.3").iterdir()}
        for name in ("ostrog.x86_64", "libhf_godot.so", "ostrog-launcher"):
            with self.subTest(binary=name):
                failed = self.package("2.0", glibc="2.35", too_new=name)
                self.assertNotEqual(failed.returncode, 0)
                self.assertIn(f"{name} requires glibc 2.39", failed.stderr)
                self.assertFalse((linux / "2.0").exists())
                self.assertEqual({p.name: p.read_bytes() for p in (linux / "1.2.3").iterdir()}, before)
                self.assert_aggregate_untouched()

    def test_same_version_can_use_a_separate_root_without_copying_other_targets(self):
        self.expect_success(self.package())
        original = self.root / "releases/linux/1.2.3"
        before = {p.name: p.read_bytes() for p in original.iterdir()}
        other_bin = self.root / "godot/bin/windows"
        other_bin.mkdir()
        (other_bin / "old.dll").write_bytes(b"foreign target marker")
        result = self.package(output_root="another run")
        self.expect_success(result)
        separate = self.root / "another run/linux/1.2.3"
        self.assertEqual({p.name for p in separate.iterdir()}, set(before))
        self.assertEqual({p.name: p.read_bytes() for p in original.iterdir()}, before)
        self.assert_aggregate_untouched()


if __name__ == "__main__":
    unittest.main()
