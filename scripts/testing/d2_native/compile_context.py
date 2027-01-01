"""Do not classify cfg from a receipt or cross-target Cargo overrides."""

import os
from pathlib import Path
import tomllib

from .contract import keys, require

STRICT_WARNING_FLAGS = "-D warnings"


def validate_environment(env, system):
    require(system in ("Darwin", "Linux", "Windows"), "unknown actual host OS")
    forbidden = {"CARGO_BUILD_TARGET", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"}
    for key, value in env.items():
        if key == "RUSTFLAGS" and value == STRICT_WARNING_FLAGS:
            continue
        override = key.startswith("CARGO_TARGET_") and key.endswith(("_RUNNER", "_RUSTFLAGS"))
        require(not value or not (key in forbidden or override), "cross-target/runner/flags override")
    return dict(host_os=system, all_features=True, cross_target=False)


def validate_config(value):
    require(type(value) is dict, "invalid Cargo configuration")
    build = value.get("build", {})
    require(not any(key in build for key in ("target", "rustflags")), "Cargo build override")
    for target in value.get("target", {}).values():
        require(type(target) is dict and not any(k in target for k in ("runner", "rustflags")),
                "Cargo target override")


def capture(root, env, system):
    result = validate_environment(env, system)
    homes = {Path(env.get("CARGO_HOME", Path.home() / ".cargo"))}
    homes.update(parent / ".cargo" for parent in (root, *root.parents))
    for directory in homes:
        for name in ("config", "config.toml"):
            path = directory / name
            if path.exists():
                require(path.is_file() and not path.is_symlink(), "nonregular Cargo config")
                validate_config(tomllib.loads(path.read_text(encoding="utf-8")))
    return result


def validate(value, expected):
    keys(value, ("host_os", "all_features", "cross_target"))
    require(type(value["all_features"]) is bool and value["all_features"] is True and
            type(value["cross_target"]) is bool and value["cross_target"] is False and
            value == expected, "compile context mismatch")
