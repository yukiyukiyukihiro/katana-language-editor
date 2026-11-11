"""Reject unrecorded compiler configuration instead of silently erasing it."""

import tomllib
from pathlib import Path

from .common import TOOLCHAIN

FORBIDDEN = {
    "RUSTFLAGS", "RUSTDOCFLAGS", "RUSTC", "RUSTDOC", "CARGO_HOME", "RUSTUP_HOME",
    "CARGO_INCREMENTAL", "CARGO_ENCODED_RUSTFLAGS", "CARGO_ENCODED_RUSTDOCFLAGS",
}
PREFIXES = ("RUSTC_", "RUSTDOC_", "CARGO_BUILD_", "CARGO_TARGET_", "CARGO_PROFILE_",
            "CARGO_UNSTABLE_", "CARGO_ENCODED_")
FIXED_ENV = {"CARGO_BUILD_JOBS", "CARGO_TARGET_DIR", "CARGO_NET_OFFLINE",
             "RUSTUP_TOOLCHAIN", "RUSTUP_AUTO_INSTALL"}


class BuildPolicyError(ValueError):
    """Actual compiler inputs are outside the independently recorded policy."""


def reject_overrides(environment):
    rejected = sorted(name for name in environment if name not in FIXED_ENV and (
        name in FORBIDDEN or name.startswith(PREFIXES)))
    if rejected:
        raise BuildPolicyError("unfrozen compiler/target override: " + ", ".join(rejected))


def require_fixed_inputs(root, environment):
    reject_overrides(environment)
    expected = dict(CARGO_BUILD_JOBS="1", CARGO_NET_OFFLINE="true",
                    CARGO_TARGET_DIR=str(root / "target"), RUSTUP_TOOLCHAIN=TOOLCHAIN,
                    RUSTUP_AUTO_INSTALL="0")
    if any(environment.get(key) != value for key, value in expected.items()):
        raise BuildPolicyError("actual build environment differs from fixed policy")


def reject_config(data, origin):
    try:
        config = tomllib.loads(data)
    except tomllib.TOMLDecodeError as error:
        raise BuildPolicyError(f"invalid Cargo configuration: {origin}") from error
    build = config.get("build", {})
    forbidden_build = {"target", "target-dir", "rustflags", "rustdocflags", "rustc",
                       "rustdoc", "rustc-wrapper", "rustc-workspace-wrapper"}
    if (type(build) is not dict or forbidden_build & set(build)
            or config.get("target") or config.get("profile")):
        raise BuildPolicyError(f"unfrozen Cargo compiler/target configuration: {origin}")
    environment = config.get("env", {})
    if type(environment) is not dict or FIXED_ENV & set(environment):
        raise BuildPolicyError(f"Cargo configuration overrides guarded environment: {origin}")
    reject_overrides(environment)


def reject_config_files(root):
    directories = [root, *root.parents]
    paths = {directory / ".cargo" / name for directory in directories
             for name in ("config", "config.toml")}
    paths.update(Path.home() / ".cargo" / name for name in ("config", "config.toml"))
    for path in sorted(paths):
        if path.exists() or path.is_symlink():
            if path.is_symlink() or not path.is_file():
                raise BuildPolicyError(f"nonregular Cargo configuration: {path}")
            reject_config(path.read_text("utf-8"), path)
