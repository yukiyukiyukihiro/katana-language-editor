import tempfile
import unittest
from pathlib import Path
import sys

DIRECTORY = Path(__file__).resolve().parent
sys.path.insert(0, str(DIRECTORY))
try:
    from kdv_preset_followup_support import KdvPresetFollowupSupport, load_api_checker
finally:
    sys.path.remove(str(DIRECTORY))


class KdvPresetFollowupTests(KdvPresetFollowupSupport, unittest.TestCase):
    def test_active_library_packages_excludes_non_workspace_dependencies(self) -> None:
        checker = load_api_checker()
        metadata = {
            "workspace_members": ["viewer 0.1.0 (path+file:///viewer)"],
            "packages": [
                {
                    "id": "viewer 0.1.0 (path+file:///viewer)",
                    "targets": [{"kind": ["lib"]}],
                },
                {
                    "id": "unrelated 0.1.0 (registry+https://example.invalid)",
                    "targets": [{"kind": ["lib"]}],
                },
            ],
        }

        packages = checker.active_library_packages(metadata)

        self.assertEqual([package["id"] for package in packages], metadata["workspace_members"])

    def test_accepts_only_unrestricted_public_preset_functions(self) -> None:
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            public_output = root / "public.md"
            public_repository = self.create_kdv_repository(root / "public", "pub")
            self.assertIn(
                "status: follow-up not required",
                self.run_followup(public_repository, public_output),
            )

            without_rg_output = root / "without-rg.md"
            self.assertIn(
                "status: follow-up not required",
                self.run_followup(public_repository, without_rg_output, without_rg=True),
            )

            inline_output = root / "inline.md"
            inline_repository = self.create_kdv_repository(
                root / "inline", "pub", inline_preset_modules=True
            )
            self.assertIn(
                "status: follow-up not required",
                self.run_followup(inline_repository, inline_output),
            )

            renamed_output = root / "renamed.md"
            renamed_repository = self.create_kdv_repository(
                root / "renamed", "pub", editor_types_dependency_name="kle"
            )
            self.assertIn(
                "status: follow-up not required",
                self.run_followup(renamed_repository, renamed_output),
            )

            split_output = root / "split.md"
            split_repository = self.create_kdv_repository(root / "split", "pub(crate)")
            self.split_preset_surface_across_workspace_packages(split_repository)
            split_result = self.run_followup(split_repository, split_output)
            self.assertIn("status: follow-up required", split_result)
            self.assertIn("## missing required markers\n- `strings::en()`", split_result)
            self.assertIn("- `locale::en_ltr()`: found", split_result)
            self.assertIn("- `settings::default_editor()`: found", split_result)

            restricted_output = root / "restricted.md"
            restricted_repository = self.create_kdv_repository(root / "restricted", "pub(crate)")
            restricted_result = self.run_followup(restricted_repository, restricted_output)
            self.assertIn("status: follow-up required", restricted_result)
            self.assertIn("- `strings::en()`", restricted_result)

            unexported_output = root / "unexported.md"
            unexported_repository = self.create_kdv_repository(
                root / "unexported", "pub", "mod"
            )
            unexported_result = self.run_followup(unexported_repository, unexported_output)
            self.assertIn("status: follow-up required", unexported_result)
            self.assertIn("- `strings::en()`", unexported_result)

            inactive_output = root / "inactive.md"
            inactive_repository = self.create_kdv_repository(
                root / "inactive", "pub", viewer_is_workspace_member=False
            )
            inactive_result = self.run_followup(inactive_repository, inactive_output)
            self.assertIn("status: follow-up required", inactive_result)
            self.assertIn("- `strings::en()`", inactive_result)

            method_output = root / "method.md"
            method_repository = self.create_kdv_repository(
                root / "method", "pub", strings_is_impl_method=True
            )
            method_result = self.run_followup(method_repository, method_output)
            self.assertIn("status: follow-up required", method_result)
            self.assertIn("- `strings::en()`", method_result)

            wrong_settings_output = root / "wrong-settings.md"
            wrong_settings_repository = self.create_kdv_repository(
                root / "wrong-settings", "pub", settings_returns_viewer_state=False
            )
            wrong_settings_result = self.run_followup(
                wrong_settings_repository, wrong_settings_output
            )
            self.assertIn("status: follow-up required", wrong_settings_result)
            self.assertIn("- `settings::default_editor()`", wrong_settings_result)

    def test_reports_only_the_missing_api_in_a_partial_surface(self) -> None:
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            output = root / "partial.md"
            repository = self.create_kdv_repository(root / "partial", "pub")
            (repository / "crates/viewer/src/locale.rs").write_text(
                "pub fn en_ltr_missing() -> katana_language_editor::Locale { "
                "katana_language_editor::Locale }\n",
                encoding="utf-8",
            )

            caller_target = root / "caller-shared-target"
            caller_target.write_text("owned by the calling runner", encoding="utf-8")
            result = self.run_followup(repository, output, caller_target=caller_target)
            self.assertEqual(caller_target.read_text(encoding="utf-8"), "owned by the calling runner")

            self.assertIn("status: follow-up required", result)
            self.assertIn("## missing required markers\n- `locale::en_ltr()`", result)
            self.assertIn("- `strings::en()`: found", result)
            self.assertIn("- `settings::default_editor()`: found", result)

    def test_registry_kle_dependency_uses_the_resolved_package_identity(self) -> None:
        api_checker = load_api_checker()
        dependency = api_checker.editor_types_dependency_spec(
            {
                "manifest_path": "/registry/cache/katana-language-editor-0.1.0/Cargo.toml",
                "source": "registry+https://github.com/rust-lang/crates.io-index",
                "version": "0.1.0",
            }
        )
        self.assertEqual(dependency, 'version = "=0.1.0"')

        with self.assertRaises(ValueError):
            api_checker.editor_types_dependency_spec(
                {
                    "manifest_path": "/registry/cache/katana-language-editor-0.1.0/Cargo.toml",
                    "source": "registry+https://example.invalid/index",
                    "version": "0.1.0",
                }
            )


if __name__ == "__main__":
    unittest.main()
