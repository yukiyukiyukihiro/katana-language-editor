"""Fixture-only context confidentiality and unchanged fail-closed contracts."""

import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from . import generation as G


class KeyOnlyEnvironment:
    def __init__(self, values):
        self._values = dict(values)

    def __iter__(self):
        return iter(self._values)

    def __contains__(self, key):
        return key in self._values

    def __getitem__(self, key):
        if key not in G.OPERATIONAL_KEYS:
            raise AssertionError("unknown environment value read")
        return self._values[key]

    def items(self):
        raise AssertionError("environment values enumerated")

    def get(self, key, default=None):
        return self[key] if key in self else default


class ContextRedactionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve() / "root"
        self.root.mkdir()
        self.home = self.root / "home"
        self.home.mkdir()
        home = patch.object(Path, "home", return_value=self.home)
        home.start()
        self.addCleanup(home.stop)
        self.binding = {key: "a" * 64 for key in G.CONTEXT_BINDING}
        self.binding.update(frame_id="fixture-frame", run_id="fixture-run", cwd=str(self.root),
                            target="aarch64-apple-darwin", locked=True, toolchain="1.99.1")
        self.binding = G.context_binding(self.binding, self.root / G.FRESH_CONTROLLER_RELATIVE / "frame")
        target = str(self.root / "tmp/acceptance/kle-owned-runtime-build-20261022")
        output = self.root / G.FRESH_CONTROLLER_RELATIVE
        self.operational = {
            "CARGO_BUILD_JOBS": "1", "CARGO_NET_OFFLINE": "true", "CARGO_INCREMENTAL": "0",
            "CARGO_TARGET_DIR": target, "RUSTUP_TOOLCHAIN": "1.99.1", "RUST_TEST_THREADS": "1",
            "RAYON_NUM_THREADS": "1", "KATANA_AUTHORING_ORACLE_TARGET": target,
            "KATANA_REPO": str(self.root) + "/../katana", "RUNNER_TEMP": str(output / "reference-cache"),
            "KLE_GATE_OUTPUT": str(output), "KLE_METADATA_OUTPUT": str(output), "KLE_NONCOMPETING_RUN": "1"}

    def context(self, environ):
        return G.bind_context(G.cargo_context(self.root, environ), self.binding)

    def test_unknown_prefixes_persist_only_keys_and_fixed_marker(self):
        keys = ("CARGO_UNKNOWN", "CARGO_REGISTRY_TOKEN", "CARGO_REGISTRIES_FIXTURE_TOKEN",
                "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUST_LOG", "KLE_UNKNOWN",
                "KATANA_OFFICE_TOKEN", "KATANA_SERIES_GENERIC_TOKEN", "RAYON_UNKNOWN",
                "CARGOANY", "RUSTANY")
        for key in keys:
            with self.subTest(key=key):
                secret = "unknownsecret-fixture-" + key
                context = self.context({**self.operational, key: secret})
                self.assertEqual(context["environment"], {key: "<redacted>"})
                path = self.root / G.CONTEXT_OUTPUT
                path.write_bytes(json.dumps(context, sort_keys=True).encode())
                output = path.read_bytes()
                self.assertNotIn(secret.encode(), output)
                self.assertNotIn(b"unknownsecret", output)
                self.assertIn(key.encode(), output)
                with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
                    G.require_context(json.loads(output), self.binding)

    def test_unknown_values_are_never_read_including_cargo_home(self):
        environ = KeyOnlyEnvironment({**self.operational, "CARGO_HOME": object(),
                                     "RUSTFLAGS": object(), "CARGO_REGISTRY_TOKEN": object(),
                                     "KATANA_OFFICE_TOKEN": object(), "UNRELATED_TOKEN": object()})
        context = self.context(environ)
        self.assertEqual(context["environment"], {
            key: "<redacted>" for key in ("CARGO_HOME", "RUSTFLAGS", "CARGO_REGISTRY_TOKEN", "KATANA_OFFICE_TOKEN")})
        self.assertEqual(context["operational"], self.operational)
        json.dumps(context)
        with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
            G.require_context(context, self.binding)

    def test_unknown_value_changes_cannot_change_serialized_context_or_hash(self):
        for index, value in enumerate(("unknownsecret", "--cfg fixture_secret", "", None, object())):
            with self.subTest(index=index, value_type=type(value).__name__):
                context = self.context({**self.operational, "RUSTFLAGS": value})
                expected = {"environment": {"RUSTFLAGS": "<redacted>"}, "operational": self.operational,
                            "cargo_config_files": {}, "binding": self.binding}
                self.assertEqual(json.dumps(context, sort_keys=True), json.dumps(expected, sort_keys=True))
                self.assertEqual(G.canonical_sha(context), G.canonical_sha(expected))
                with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
                    G.require_context(context, self.binding)

    def test_unrelated_environment_is_ignored_without_reading_values(self):
        context = self.context(KeyOnlyEnvironment({**self.operational, "UNRELATED_TOKEN": object()}))
        self.assertEqual(context["environment"], {})
        G.require_context(context, self.binding)

    def test_known_canonical_context_retains_all_13_values_and_binding(self):
        self.assertEqual(len(self.operational), 13)
        self.assertEqual(G.operational_environment(self.root, self.binding["frame"]), self.operational)
        context = self.context(self.operational)
        expected = {"environment": {}, "operational": self.operational,
                    "cargo_config_files": {}, "binding": self.binding}
        self.assertEqual(context, expected)
        self.assertEqual(G.canonical_sha(context), G.canonical_sha(expected))
        G.require_context(json.loads(json.dumps(context)), self.binding)

    def test_every_operational_value_remains_exact_and_string_typed(self):
        for key in self.operational:
            for value in (self.operational[key] + "-injected", 1, True, None):
                with self.subTest(key=key, value_type=type(value).__name__):
                    context = self.context({**self.operational, key: value})
                    self.assertEqual(context["operational"][key], value)
                    with self.assertRaisesRegex(ValueError, "fixed controller expectations"):
                        G.require_context(context, self.binding)

    def test_missing_and_extra_operational_fields_remain_rejected(self):
        for key in self.operational:
            with self.subTest(missing=key):
                environ = dict(self.operational)
                del environ[key]
                with self.assertRaisesRegex(ValueError, "fixed controller expectations"):
                    G.require_context(self.context(environ), self.binding)
        context = self.context(self.operational)
        context["operational"]["CARGO_FUTURE_FLAG"] = "true"
        with self.assertRaisesRegex(ValueError, "fixed controller expectations"):
            G.require_context(context, self.binding)

    def test_every_binding_field_and_equal_bool_integer_remain_rejected(self):
        for key in self.binding:
            context = self.context(self.operational)
            context["binding"][key] = 1 if key == "locked" else "injected"
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "binding disagreement"):
                G.require_context(context, self.binding)

    def test_fixture_config_evidence_still_hashes_and_rejects(self):
        for directory in (self.root / ".cargo", self.home / ".cargo"):
            directory.mkdir()
            path = directory / "config.toml"
            path.write_text("[build]\njobs = 1\n")
            context = self.context(self.operational)
            self.assertEqual(context["cargo_config_files"][str(path)], G.sha(path))
            with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
                G.require_context(context, self.binding)

    def test_unknown_cargo_home_never_becomes_a_config_evidence_path(self):
        cargo_home = self.root / "unknownsecret-cargo-home"
        cargo_home.mkdir()
        (cargo_home / "config.toml").write_text("[build]\njobs = 1\n")
        context = self.context({**self.operational, "CARGO_HOME": str(cargo_home)})
        self.assertEqual(context["environment"], {"CARGO_HOME": "<redacted>"})
        self.assertNotIn(b"unknownsecret", json.dumps(context).encode())
        with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
            G.require_context(context, self.binding)

    def test_legacy_raw_unknown_context_is_still_rejected(self):
        context = self.context(self.operational)
        context["environment"]["RUSTFLAGS"] = "unknownsecret-fixture-only"
        with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
            G.require_context(context, self.binding)
