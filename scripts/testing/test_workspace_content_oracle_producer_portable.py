"""Portable parser/configuration units; no POSIX positive or runtime claim."""

import os
import runpy
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

from workspace_content_oracle_producer import produce
from workspace_content_oracle_producer import common, platforms
from workspace_content_oracle_producer.channel import receive_context
from workspace_content_oracle_producer.environment import BuildPolicyError, reject_config, reject_overrides


class PortableAdmission(unittest.TestCase):
    def test_root_is_derived_from_real_module_checkout(self):
        common.OUTPUT.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=common.OUTPUT) as directory:
            root = Path(directory)
            source = root / "scripts/testing/workspace_content_oracle_producer/common.py"
            source.parent.mkdir(parents=True)
            source.write_text(Path(common.__file__).read_text("utf-8"), encoding="utf-8")
            namespace = runpy.run_path(str(source))
            self.assertEqual(namespace["ROOT"], root.resolve())
            self.assertEqual(namespace["OUTPUT"], root.resolve() / "tmp/acceptance/oracle-producer-20261022")
            with self.assertRaises(ValueError):
                namespace["fixed_frame"](common.ROOT, None)

    def test_windows_condition_imports_without_fcntl_and_refuses_execution(self):
        source = Path(platforms.__file__).read_text("utf-8")
        namespace = {"__name__": "platform_unit"}
        with patch.object(os, "name", "nt"), patch.object(sys, "platform", "win32"):
            with patch.dict(sys.modules, {"fcntl": None}):
                exec(compile(source, "platforms-unit", "exec"), namespace)
                self.assertIsNone(namespace["fcntl"])
                with self.assertRaises(namespace["UnsupportedPlatformError"]):
                    namespace["require_controller_platform"]()
        for platform in ("win32", "linux"):
            with patch.object(sys, "platform", platform):
                with self.assertRaises(platforms.UnsupportedPlatformError):
                    produce(None, None, None)
                with self.assertRaises(platforms.UnsupportedPlatformError):
                    receive_context(None, None, None)

    def test_unfrozen_environment_is_rejected_including_empty_wrapper_values(self):
        names = ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER",
                 "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_TARGET", "CARGO_BUILD_RUSTFLAGS",
                 "CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER", "CARGO_PROFILE_DEV_OPT_LEVEL")
        for name in names:
            for value in ("", "unit override"):
                with self.subTest(name=name, value=value), self.assertRaises(BuildPolicyError):
                    reject_overrides({name: value})

    def test_cargo_config_compiler_overrides_are_not_silently_erased(self):
        for data in ('[build]\nrustflags=["-Copt-level=3"]', '[target.x]\nlinker="foreign"',
                     '[env]\nRUSTC_WRAPPER="foreign"', '[env]\nCARGO_BUILD_JOBS="2"'):
            with self.subTest(data=data), self.assertRaises(BuildPolicyError):
                reject_config(data, "unit fixture")
        reject_config('[net]\noffline=true', "unit fixture")


if __name__ == "__main__":
    unittest.main()
