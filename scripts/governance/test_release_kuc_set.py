import importlib.util
import pathlib
import subprocess
import sys
import tempfile
import unittest


ROOT = pathlib.Path(__file__).resolve().parents[2]
HELPER = ROOT / "scripts/release/kuc_release_set.py"
MAX_SOURCE_LINES = 200
sys.path.insert(0, str(HELPER.parent))
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from release_kuc_cli_cases import (  # noqa: E402
    assert_invalid_manifest_rejected,
    assert_offline_path_patch_rejected,
)
from release_kuc_test_fixtures import (  # noqa: E402
    EXPECTED_VERSION,
    lockfile,
    manifest,
    metadata,
)

SPEC = importlib.util.spec_from_file_location("kuc_release_set", HELPER)
assert SPEC is not None and SPEC.loader is not None
kuc_release_set = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(kuc_release_set)


def require_source_line_limit(source, path):
    lines = len(source.splitlines())
    if lines > MAX_SOURCE_LINES:
        raise ValueError(f"{path}: {lines} lines exceeds {MAX_SOURCE_LINES}")


class KucReleaseSetTests(unittest.TestCase):
    def test_kuc_release_python_modules_respect_source_line_limit(self):
        paths = [
            *HELPER.parent.glob("kuc_release_*.py"),
            *pathlib.Path(__file__).parent.glob("release_kuc_*.py"),
            pathlib.Path(__file__),
        ]
        for path in sorted(paths):
            require_source_line_limit(path.read_text(encoding="utf-8"), path)

    def test_kuc_release_line_limit_rejects_first_extra_line(self):
        require_source_line_limit("x\n" * MAX_SOURCE_LINES, HELPER)
        with self.assertRaisesRegex(ValueError, "201 lines exceeds 200"):
            require_source_line_limit("x\n" * (MAX_SOURCE_LINES + 1), HELPER)

    def test_reads_temporary_toml_and_accepts_only_approved_release_set(self):
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "Cargo.toml"
            path.write_text(
                f'[workspace.dependencies]\nkatana-ui-core = {{ version = "={EXPECTED_VERSION}", features = ["egui", "text-raster"] }}\n',
                encoding="utf-8",
            )
            self.assertEqual(
                kuc_release_set.validate_manifest(kuc_release_set.read_manifest(path)),
                ("katana-ui-core", EXPECTED_VERSION),
            )

    def test_rejects_old_and_unapproved_exact_versions(self):
        for version in (
            "=0.4.2", "=0.4.4", "=0.4.5", "=0.5.0", "=0.5.1", "0.4.4", "0.5.1",
            "=0.6.0", "=0.6.1", "0.6.1", "=0.7.8", "0.7.8", "=0.8.2", "0.8.2",
            "=0.8.4", "0.8.4", "=0.9.0", "0.9.0", "=0.9.1", "0.9.1",
            "=0.9.2", "0.9.2", "=0.9.3", "0.9.3", "=0.10.0", "0.10.0", "0.11.0",
        ):
            with self.subTest(version=version), self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.validate_manifest(manifest(version))

    def test_rejects_local_and_git_sources(self):
        for source in ({"path": "../katana-ui-core"}, {"git": "https://example.invalid/kuc"}):
            with self.subTest(source=source), self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.validate_manifest(manifest(**source))

    def test_rejects_non_crates_io_registry(self):
        with self.assertRaises(kuc_release_set.PolicyError):
            kuc_release_set.validate_manifest(manifest(registry="private"))

    def test_rejects_missing_features(self):
        with self.assertRaises(kuc_release_set.PolicyError):
            kuc_release_set.validate_manifest(manifest(features=["egui"]))

    def test_rejects_malformed_manifest_and_dependency_types(self):
        malformed = (
            [],
            {"workspace": []},
            {"workspace": {"dependencies": []}},
            {"workspace": {"dependencies": {"katana-ui-core": "=0.5.0"}}},
            manifest(version=0.4),
            manifest(features="egui,text-raster"),
            manifest(features=["egui", 7]),
            manifest(optional="false"),
            manifest(features=None),
            manifest(registry=5),
            manifest(package=True),
            manifest(**{"default-features": "false"}),
            manifest(path=7),
            manifest(git=[]),
        )
        for value in malformed:
            with self.subTest(value=value), self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.validate_manifest(value)

    def test_accepts_and_rejects_metadata_source_structures(self):
        kuc_release_set.validate_metadata(metadata(), lockfile())
        for source in (
            None,
            "git+https://example.invalid/kuc",
            "registry+https://example.invalid/index",
            "registry+https://github.com/rust-lang/crates.io-index-evil",
        ):
            with self.subTest(source=source), self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.validate_metadata(metadata(source), lockfile())

    def test_rejects_missing_or_malformed_workspace_consumer_metadata(self):
        malformed = (
            [],
            {},
            {"packages": []},
            {"packages": [{"name": "consumer", "dependencies": []}]},
            {"packages": [{"name": "consumer", "dependencies": [{"name": "katana-ui-core"}]}]},
        )
        for value in malformed:
            with self.subTest(value=value), self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.validate_metadata(value, lockfile())

    def test_rejects_metadata_requirements_that_differ_from_the_approved_pin(self):
        for req in (None, 4, "^0.4.4", "^0.5.1", "^0.6.0", "=0.4.2", "=0.4.4", "=0.4.5", "=0.5.0", "=0.5.1", "=0.6.0"):
            with self.subTest(req=req), self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.validate_metadata(metadata(req=req), lockfile())

    def test_rejects_patched_resolution_even_when_declaration_is_crates_io(self):
        patched = "path+file:///tmp/patched-kuc"
        with self.assertRaises(kuc_release_set.PolicyError):
            kuc_release_set.validate_metadata(metadata(resolved_source=patched), lockfile())

    def test_rejects_duplicate_missing_and_invalid_lock_entries(self):
        with self.assertRaises(kuc_release_set.PolicyError):
            kuc_release_set.validate_metadata(metadata(), {"package": []})
        duplicate_lock = lockfile()
        duplicate_lock["package"].append(dict(duplicate_lock["package"][0]))
        with self.assertRaises(kuc_release_set.PolicyError):
            kuc_release_set.validate_metadata(metadata(), duplicate_lock)
        for checksum in ("bad", "A" * 64):
            with self.subTest(checksum=checksum), self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.validate_metadata(metadata(), lockfile(checksum=checksum))
        with self.assertRaises(kuc_release_set.PolicyError):
            kuc_release_set.validate_metadata(metadata(), lockfile(source="registry+https://example.invalid/index"))

    def test_rejects_multiple_resolved_kuc_packages(self):
        value = metadata()
        second_id = f"katana-ui-core {EXPECTED_VERSION} (git+https://example.invalid/kuc)"
        value["packages"].append({"name": "katana-ui-core", "id": second_id, "version": EXPECTED_VERSION, "source": "git+https://example.invalid/kuc", "checksum": None, "dependencies": []})
        value["resolve"]["nodes"][0]["deps"].append({"name": "katana-ui-core", "pkg": second_id})
        value["resolve"]["nodes"].append({"id": second_id, "deps": []})
        with self.assertRaises(kuc_release_set.PolicyError):
            kuc_release_set.validate_metadata(value, lockfile())

    def test_release_entrypoints_share_the_common_validator(self):
        calls = {
            "publish-crates.sh": '  kuc_release_set="$(python3 "${SCRIPT_DIR}/kuc_release_set.py" --manifest "${workspace_manifest}")"',
            "verify-release-blockers.sh": 'if ! kuc_dependency_output="$(python3 "${SCRIPT_DIR}/kuc_release_set.py" --manifest "${PWD}/Cargo.toml" 2>&1)"; then',
        }
        for name, command in calls.items():
            source = (ROOT / "scripts/release" / name).read_text(encoding="utf-8")
            with self.subTest(script=name):
                self.assertEqual(source.splitlines().count(command), 1)
                self.assertNotIn('if version != "=0.4.2":', source)

    def test_manifest_io_and_toml_errors_are_policy_failures(self):
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "Cargo.toml"
            with self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.read_manifest(path)
            path.write_text("[broken\n", encoding="utf-8")
            with self.assertRaises(kuc_release_set.PolicyError):
                kuc_release_set.read_manifest(path)

    def test_invalid_cli_manifest_rejects_before_cargo_or_publication(self):
        assert_invalid_manifest_rejected(self, HELPER, EXPECTED_VERSION)

    def test_real_offline_path_patch_resolution_is_rejected_by_cli(self):
        assert_offline_path_patch_rejected(self, HELPER, EXPECTED_VERSION)

    def test_release_shell_scripts_parse_without_execution(self):
        for name in ("publish-crates.sh", "verify-release-blockers.sh"):
            with self.subTest(script=name):
                subprocess.run(
                    ["bash", "-n", str(ROOT / "scripts/release" / name)],
                    check=True, capture_output=True, text=True, timeout=10,
                )


if __name__ == "__main__":
    unittest.main()
