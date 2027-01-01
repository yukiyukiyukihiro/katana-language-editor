"""Pure inventory/cfg regression contracts, no Cargo execution."""

import copy
import unittest

from d2_native.compile_context import validate_config, validate_environment
from d2_native.output import inventory
from d2_native.process import listing
from d2_native.supplement_policy import ALWAYS, MAC, observed, select
from d2_native.vtwo_test_support import base_fixture, supplemental_fixture


class SupplementTests(unittest.TestCase):
    def test_pretty_plan_and_realistic_footer(self):
        for scope in ("all", "coverage", "host", "root", "doc"):
            args = listing(scope, 1)
            self.assertEqual(args[args.index("--format") + 1], "pretty")
        raw = b"    Running tests/test.rs (target/debug/deps/test-0123456789abcdef)\na: test\n\n1 test, 0 benchmarks\n"
        self.assertEqual(inventory(raw, 0), [("test", "a")])

    def test_footer_failures_and_actual_exit(self):
        raw = b"    Running tests/test.rs (target/debug/deps/test-0123456789abcdef)\na: test\n\n1 test, 0 benchmarks\n"
        for value in (raw.replace(b"1 test, 0 benchmarks\n", b""), raw + b"1 test, 0 benchmarks\n",
                      raw.replace(b"1 test", b"2 tests")):
            with self.assertRaises(ValueError):
                inventory(value, 0)
        with self.assertRaises(ValueError):
            inventory(raw, 1)

    def test_linux_windows_required_and_absent(self):
        for system in ("Linux", "Windows"):
            required, absent = select(supplemental_fixture(), base_fixture(), system)
            self.assertEqual((required, absent), (set(ALWAYS), set(MAC)))
            self.assertFalse(required & absent)
            self.assertEqual(len(required | absent), 13)
            observed(required, absent, required, required)

    def test_mac_all_thirteen(self):
        required, absent = select(supplemental_fixture(), base_fixture(), "Darwin")
        self.assertEqual(required, set(ALWAYS) | set(MAC))
        self.assertFalse(absent)
        observed(required, absent, required, required)

    def test_missing_required_and_absence_contamination(self):
        for system in ("Darwin", "Linux", "Windows"):
            required, absent = select(supplemental_fixture(), base_fixture(), system)
            for missing in required:
                with self.assertRaises(ValueError):
                    observed(required, absent, required - {missing}, required)
                with self.assertRaises(ValueError):
                    observed(required, absent, required, required - {missing})
            if absent:
                with self.assertRaises(ValueError):
                    observed(required, absent, required | absent, required)
                with self.assertRaises(ValueError):
                    observed(required, absent, required, required | absent)

    def test_closed_literal_schema(self):
        for field, value in (("cfg", "unknown"), ("cfg", "always"), ("id", "unknown"), ("package", "unknown")):
            manifest = supplemental_fixture()
            index = next(i for i, row in enumerate(manifest["rust_ids"])
                         if row["cfg"] == "macos-native-acceptance") if value == "always" else 0
            manifest["rust_ids"][index][field] = value
            with self.assertRaises(ValueError):
                select(manifest, base_fixture(), "Darwin")
        for mode in ("missing", "duplicate", "extra"):
            manifest = supplemental_fixture()
            if mode == "missing":
                manifest["rust_ids"].pop()
            elif mode == "duplicate":
                manifest["rust_ids"][0] = copy.deepcopy(manifest["rust_ids"][1])
            else:
                manifest["rust_ids"][0]["skip"] = True
            with self.assertRaises(ValueError):
                select(manifest, base_fixture(), "Darwin")

    def test_cross_target_environment_rejected(self):
        for key in ("CARGO_BUILD_TARGET", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS",
                    "CARGO_BUILD_RUSTFLAGS", "CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER"):
            with self.assertRaises(ValueError):
                validate_environment({key: "override"}, "Darwin")
        self.assertEqual(validate_environment({}, "Windows")["host_os"], "Windows")

    def test_fixed_warning_denial_preserves_native_compile_context(self):
        for system in ("Darwin", "Linux", "Windows"):
            with self.subTest(system=system):
                self.assertEqual(
                    validate_environment({"RUSTFLAGS": "-D warnings"}, system),
                    validate_environment({}, system),
                )

    def test_warning_denial_does_not_admit_other_compilation_flags(self):
        for value in ("-D warnings --cfg test", "--cfg spoof -D warnings",
                      "-D warnings --target foreign", "-D warnings -A warnings",
                      "-D warnings\n--cfg spoof", "-Dwarnings", "-D warnings "):
            with self.subTest(value=value), self.assertRaises(ValueError):
                validate_environment({"RUSTFLAGS": value}, "Darwin")
        for key in ("CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS",
                    "CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate_environment({key: "-D warnings"}, "Darwin")

    def test_cross_target_config_rejected(self):
        for value in ({"build": {"target": "foreign"}}, {"build": {"rustflags": []}},
                      {"target": {"cfg(macos)": {"runner": "custom"}}}):
            with self.assertRaises(ValueError):
                validate_config(value)

    def test_unknown_compile_os_rejected(self):
        with self.assertRaises(ValueError):
            select(supplemental_fixture(), base_fixture(), "receipt-self-claim")
