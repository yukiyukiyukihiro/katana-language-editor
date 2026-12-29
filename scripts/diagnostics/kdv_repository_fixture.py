import subprocess
from pathlib import Path


class KdvRepositoryFixture:
    def create_kdv_repository(
        self,
        root: Path,
        strings_visibility: str,
        strings_export: str = "pub",
        viewer_is_workspace_member: bool = True,
        strings_is_impl_method: bool = False,
        settings_returns_viewer_state: bool = True,
        inline_preset_modules: bool = False,
        editor_types_dependency_name: str = "katana-language-editor",
    ) -> Path:
        repository = root / "katana-document-viewer"
        source = repository / "crates/viewer/src"
        editor_types = repository / "crates/kle-types/src"
        source.mkdir(parents=True)
        editor_types.mkdir(parents=True)
        members = (
            '["crates/viewer", "crates/kle-types"]'
            if viewer_is_workspace_member
            else '["crates/kle-types"]'
        )
        (repository / "Cargo.toml").write_text(
            f"[workspace]\nmembers = {members}\nresolver = \"2\"\n", encoding="utf-8"
        )
        editor_types_dependency = (
            'katana-language-editor = { path = "../kle-types" }'
            if editor_types_dependency_name == "katana-language-editor"
            else f'{editor_types_dependency_name} = {{ package = "katana-language-editor", path = "../kle-types" }}'
        )
        (source.parent / "Cargo.toml").write_text(
            '[package]\nname = "viewer"\nversion = "0.1.0"\nedition = "2024"\n'
            f'[dependencies]\n{editor_types_dependency}\n',
            encoding="utf-8",
        )
        (editor_types.parent / "Cargo.toml").write_text(
            '[package]\nname = "katana-language-editor"\nversion = "0.1.0"\nedition = "2024"\n',
            encoding="utf-8",
        )
        (editor_types / "lib.rs").write_text(
            'pub struct Strings;\npub struct Locale;\n',
            encoding="utf-8",
        )
        if inline_preset_modules:
            (source / "lib.rs").write_text(
                (
                    "extern crate kle as katana_language_editor;\n"
                    if editor_types_dependency_name == "kle"
                    else ""
                )
                + "pub mod strings { pub fn en() -> katana_language_editor::Strings { "
                "katana_language_editor::Strings } }\n"
                "pub mod locale { pub fn en_ltr() -> katana_language_editor::Locale { "
                "katana_language_editor::Locale } }\n"
                "pub struct ViewerSettingsState;\n"
                "pub mod settings { pub fn default_editor() -> crate::ViewerSettingsState { "
                "crate::ViewerSettingsState } }\n",
                encoding="utf-8",
            )
            self.generate_lockfile(repository)
            return repository
        (source / "lib.rs").write_text(
            (
                "extern crate kle as katana_language_editor;\n"
                if editor_types_dependency_name == "kle"
                else ""
            )
            + f"{strings_export} mod strings;\npub mod locale;\npub mod settings;\n",
            encoding="utf-8",
        )
        self.write_module(source, "strings", strings_visibility, "en", "Strings", strings_is_impl_method)
        self.write_module(source, "locale", "pub", "en_ltr", "Locale")
        if settings_returns_viewer_state:
            self.write_module(
                source,
                "settings",
                "pub",
                "default_editor",
                "ViewerSettingsState",
                return_from_kdv=True,
            )
        else:
            self.write_module(source, "settings", "pub", "default_editor", "Strings")
        self.generate_lockfile(repository)
        return repository

    def generate_lockfile(self, repository: Path) -> None:
        subprocess.run(
            ["cargo", "generate-lockfile", "--manifest-path", str(repository / "Cargo.toml")],
            check=True,
            capture_output=True,
            text=True,
        )

    def split_preset_surface_across_workspace_packages(self, repository: Path) -> None:
        workspace = repository / "Cargo.toml"
        workspace.write_text(
            workspace.read_text(encoding="utf-8").replace(
                '"crates/kle-types"]', '"crates/kle-types", "crates/strings-only"]'
            ),
            encoding="utf-8",
        )
        source = repository / "crates/strings-only/src"
        source.mkdir(parents=True)
        (source.parent / "Cargo.toml").write_text(
            '[package]\nname = "strings-only"\nversion = "0.1.0"\nedition = "2024"\n'
            '[dependencies]\nkatana-language-editor = { path = "../kle-types" }\n',
            encoding="utf-8",
        )
        (source / "lib.rs").write_text(
            "pub mod strings { pub fn en() -> katana_language_editor::Strings { "
            "katana_language_editor::Strings } }\n",
            encoding="utf-8",
        )
        self.generate_lockfile(repository)

    def write_module(
        self,
        source: Path,
        module: str,
        visibility: str,
        function: str,
        return_type: str,
        is_impl_method: bool = False,
        return_from_kdv: bool = False,
    ) -> None:
        return_path = (
            f"crate::{return_type}" if return_from_kdv else f"katana_language_editor::{return_type}"
        )
        contents = (
            f"{visibility} fn {function}() -> {return_path} "
            f"{{ {return_path} }}\n"
        )
        if is_impl_method:
            contents = (
                "pub struct Presets;\n"
                f"impl Presets {{ {visibility} fn {function}() -> "
                f"katana_language_editor::{return_type} {{ katana_language_editor::{return_type} }} }}\n"
            )
        if visibility == "pub(crate)":
            call = f"Presets::{function}()" if is_impl_method else f"{function}()"
            contents += f"pub fn exercise_restricted_fixture() {{ let _ = {call}; }}\n"
        (source / f"{module}.rs").write_text(
            contents, encoding="utf-8"
        )
        if return_from_kdv:
            (source / "lib.rs").write_text(
                (source / "lib.rs").read_text(encoding="utf-8")
                + f"pub struct {return_type};\n",
                encoding="utf-8",
            )
