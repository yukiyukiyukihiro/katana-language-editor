import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest


ROOT = pathlib.Path(__file__).resolve().parents[2]
JUSTFILE = ROOT / "Justfile"
PACKAGES = ("katana-language-editor", "katana-language-editor-egui")
LICENSE_TEXT = "KatanA test license\n"


class ReleasePackageLicenseTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name)
        self.cargo_home = self.root / "cargo-home"
        self.workspace()

    def workspace(self, *, exclude_license=False):
        for package in PACKAGES:
            crate = self.root / "crates" / package
            (crate / "src").mkdir(parents=True, exist_ok=True)
            (crate / "src/lib.rs").write_text("", encoding="utf-8")
            exclude = '\nexclude = ["LICENSE"]' if exclude_license and package == PACKAGES[0] else ""
            (crate / "Cargo.toml").write_text(
                "[package]\n"
                f'name = "{package}"\n'
                'version = "0.1.0"\n'
                'edition = "2024"\n'
                f"{exclude}\n",
                encoding="utf-8",
            )
            (crate / "LICENSE").write_text(LICENSE_TEXT, encoding="utf-8")

        (self.root / "Cargo.toml").write_text(
            '[workspace]\nmembers = [\n'
            + "".join(f'    "crates/{package}",\n' for package in PACKAGES)
            + ']\nresolver = "3"\n',
            encoding="utf-8",
        )
        (self.root / "LICENSE").write_text(LICENSE_TEXT, encoding="utf-8")
        shutil.copyfile(JUSTFILE, self.root / "Justfile")
        shutil.copytree(ROOT / "scripts/recipes", self.root / "scripts/recipes", dirs_exist_ok=True)

        environment = self.environment()
        generated = subprocess.run(
            ["cargo", "generate-lockfile", "--offline"],
            cwd=self.root,
            env=environment,
            capture_output=True,
            text=True,
            timeout=30,
            check=False,
        )
        self.assertEqual(generated.returncode, 0, generated.stderr)

    def environment(self):
        return {
            **os.environ,
            "RTK": "",
            "CARGO": "cargo",
            "CARGO_HOME": str(self.cargo_home),
            "CARGO_NET_OFFLINE": "true",
            "CARGO_TARGET_DIR": str(self.root / "target"),
        }

    def run_recipe(self):
        return subprocess.run(
            ["just", "--justfile", str(self.root / "Justfile"), "release-package-license-check"],
            cwd=self.root,
            env=self.environment(),
            capture_output=True,
            text=True,
            timeout=60,
            check=False,
        )

    def test_accepts_matching_license_listed_in_both_packages(self):
        result = self.run_recipe()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_rejects_changed_crate_license(self):
        (self.root / "crates" / PACKAGES[0] / "LICENSE").write_text("different\n", encoding="utf-8")
        result = self.run_recipe()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("LICENSE is missing or differs from the repository LICENSE", result.stderr)

    def test_rejects_missing_crate_license(self):
        (self.root / "crates" / PACKAGES[0] / "LICENSE").unlink()
        result = self.run_recipe()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("LICENSE is missing or differs from the repository LICENSE", result.stderr)

    def test_rejects_manifest_excluding_license(self):
        self.workspace(exclude_license=True)
        result = self.run_recipe()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("does not contain exactly one LICENSE entry", result.stderr)

    def test_release_routes_check_license_before_packaging(self):
        for recipe in ("release-verify", "release-preflight-check"):
            result = subprocess.run(
                ["just", "--dry-run", recipe],
                cwd=self.root,
                env=self.environment(),
                capture_output=True,
                text=True,
                timeout=30,
                check=True,
            )
            commands = result.stderr.splitlines()
            license_check = next(index for index, line in enumerate(commands)
                                 if "cmp -s LICENSE " in line)
            package_commands = [
                (index, line)
                for index, line in enumerate(commands)
                if "cargo package" in line and "-p katana-language-editor" in line
            ]
            self.assertEqual(len(package_commands), 1, recipe)
            package_index, package_command = package_commands[0]
            self.assertIn(
                "-p katana-language-editor -p katana-language-editor-egui --locked --allow-dirty",
                package_command,
                recipe,
            )
            self.assertNotIn("--no-verify", package_command, recipe)
            self.assertLess(license_check, package_index, recipe)


if __name__ == "__main__":
    unittest.main()
