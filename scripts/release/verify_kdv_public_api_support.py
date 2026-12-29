from __future__ import annotations

import json
import subprocess
from pathlib import Path


def active_library_package(metadata: dict[str, object], source: Path) -> dict[str, object] | None:
    for package in metadata["packages"]:
        for target in package["targets"]:
            if "lib" in target["kind"] and Path(target["src_path"]).resolve() == source:
                return package
    return None


def active_library_packages(metadata: dict[str, object]) -> list[dict[str, object]]:
    members = metadata.get("workspace_members")
    if not isinstance(members, list):
        return []
    member_ids = {member for member in members if isinstance(member, str)}
    return [
        package for package in metadata["packages"]
        if package.get("id") in member_ids
        and any("lib" in target["kind"] for target in package["targets"])
    ]


def editor_types_package(metadata: dict[str, object], audited: dict[str, object]) -> dict[str, object] | None:
    audited_id = audited.get("id")
    resolve = metadata.get("resolve")
    if not isinstance(audited_id, str) or not isinstance(resolve, dict):
        return None
    nodes = resolve.get("nodes")
    if not isinstance(nodes, list):
        return None
    node = next((item for item in nodes if item.get("id") == audited_id), None)
    if not isinstance(node, dict) or not isinstance(node.get("deps"), list):
        return None
    package_ids = {dep.get("pkg") for dep in node["deps"] if isinstance(dep.get("pkg"), str)}
    return next(
        (package for package in metadata["packages"]
         if package.get("id") in package_ids
         and package.get("name") == "katana-language-editor"),
        None,
    )


def editor_types_dependency_spec(editor_types: dict[str, object]) -> str:
    source = editor_types.get("source")
    if source is None:
        return f"path = {json.dumps(str(Path(editor_types['manifest_path']).parent))}"
    if source == "registry+https://github.com/rust-lang/crates.io-index":
        return f'version = {json.dumps("=" + editor_types["version"])}'
    raise ValueError("KLE package source is neither a local path nor a registry package")


def write_consumer(root: Path, package: dict[str, object], editor_types: dict[str, object], required: list[tuple[str, str]]) -> Path:
    manifest = Path(package["manifest_path"])
    (root / "Cargo.toml").write_text(
        "[package]\nname = \"kle-kdv-api-audit\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"
        "\n[dependencies]\nkdv_audit_target = { package = "
        f"{json.dumps(package['name'])}, path = {json.dumps(str(manifest.parent))} }}\n"
        "kle_preset_types = { package = \"katana-language-editor\", "
        f"{editor_types_dependency_spec(editor_types)} }}\n",
        encoding="utf-8",
    )
    source = root / "src"
    source.mkdir()
    types = {"strings": "kle_preset_types::Strings", "locale": "kle_preset_types::Locale", "settings": "kdv_audit_target::ViewerSettingsState"}
    assertions = " ".join(f"let _: {types[module]} = kdv_audit_target::{module}::{function}();" for module, function in required)
    (source / "main.rs").write_text(f"fn main() {{ {assertions} }}\n", encoding="utf-8")
    return root / "Cargo.toml"


def check_consumer(manifest: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["cargo", "check", "--quiet", "--manifest-path", str(manifest), "--target-dir", str(manifest.parent / "target")],
        capture_output=True, text=True, check=False,
    )
