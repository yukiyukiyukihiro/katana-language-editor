import json
import subprocess
from unittest.mock import patch
import host_effect_join as join
from host_join_fixture import (
    RUN_ID, ATTEMPT, SHA, SOURCE_ARGS,
    JUMP_FINGERPRINT, EXPECTED, _collapse_archive, _profiles,
    _jump_archive,
)


class JoinChecks:
    def check_collapse_members(self):
        files = _collapse_archive()
        join.validate_archive_shape(files)
        files["evidence/extra.json"] = b"{}"
        with self.assertRaises(ValueError):
            join.validate_archive_shape(files)

    def reject_duplicate_identity(self):
        profiles = _profiles()
        files = profiles["linux"]["files"]
        files["host-effect.json"] = b'{"leaf_id":"wrong",' + files["host-effect.json"][1:]
        self._reject_before_cargo(profiles, "duplicate host-effect binding record field")

    def reject_positional_expected(self, args):
        with self.assertRaises(TypeError):
            join.verify_all(*args)
        with self.assertRaises(TypeError):
            join.verify_all(*args, *EXPECTED.values())

    def reject_malformed_command(self):
        with self.assertRaises(ValueError):
            join._command("42", "macos-latest", ["--input", "x"])

    def _reject_before_cargo(self, profiles, message, **options):
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join.subprocess, "run") as cargo):
            with self.assertRaisesRegex(ValueError, message):
                join.verify_all(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED, **options)
            cargo.assert_not_called()

    def check_locked_command(self):
        command = join._command("42", "macos-latest", [
            "--input", "input.json", "--source-closure", "closure.json",
            "--branches", "branches.json", "--mapping", "mapping.json",
        ])
        self.assertEqual(command[:6], ["cargo", "run", "--locked", "-p", "katana-parity-check", "--"])
        self.assertIn("validate-host-effect-binding", command)

    def check_jump_members(self):
        for name in _jump_archive():
            files = _jump_archive()
            del files[name]
            with self.assertRaises(ValueError, msg=name):
                join.validate_archive_shape(files)
        for name in ("evidence/workspace-before.json", "evidence/workspace-effect.json",
                     "evidence/result-applied.png", "evidence/preview-only/result-input.png",
                     "evidence/../result-input.png", "evidence/Result-input.png"):
            files = {**_jump_archive(), name: b"extra"}
            with self.assertRaises(ValueError, msg=name):
                join.validate_archive_shape(files)

    def check_jump_indexes(self):
        path = "evidence/functional-stage-index.json"
        files = _jump_archive()
        index = json.loads(files[path])
        for change in ({"input_origin": "native"}, {"input_stage": "result-input"},
                       {"input_dimensions": [True, 1]}, {"input_dimensions": [1, 0]},
                       {"settled_dimensions": [1, 2**32]}, {"settled_dimensions": [1.0, 1]},
                       {"settled_dimensions": [1]}, {"settled_dimensions": None},
                       {"schema": "kle.functional-workspace-markdown-jump-index.v2"},
                       {"schema": "kle.functional-deferred-tab-index.v5"}):
            files[path] = json.dumps({**index, **change}).encode()
            with self.assertRaises(ValueError, msg=str(change)):
                join.validate_archive_shape(files)
        del index["settled_dimensions"]
        files[path] = json.dumps(index).encode()
        with self.assertRaises(ValueError):
            join.validate_archive_shape(files)
        files[path] = _jump_archive()[path].replace(b"{", b'{"input_dimensions":[1,1],', 1)
        with self.assertRaises(ValueError):
            join.validate_archive_shape(files)

    def check_authenticated_bindings(self):
        profiles = _profiles()
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles) as auth,
              patch.object(join.subprocess, "run") as cargo):
            result = join.verify_all(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED)
            auth.assert_called_once_with(RUN_ID, ATTEMPT, SHA)
            self.assertEqual(result, {
                key: {"profile_id": profile_id, "diagnostic": "passed",
                      "provenance": "authenticated-github-archive"}
                for key, profile_id in join.PROFILES.items()
            })
            self.assertEqual([call.args[0][-1] for call in cargo.call_args_list],
                             list(join.PROFILES.values()))
            cargo.side_effect = [None, None, subprocess.CalledProcessError(1, "cargo")]
            with self.assertRaises(subprocess.CalledProcessError):
                join.verify_all(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED)
            cargo.side_effect = None
            archives = join.collect_diagnostic_archives(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED)
        self.assertEqual(join.diagnostic_summary(archives), result)
        self.assertEqual(tuple(item.runner_profile for item in archives), tuple(join.PROFILES))
        for item in archives:
            authenticated = profiles[item.runner_profile]
            self.assertEqual((item.run_id, item.run_attempt, item.candidate_sha), (RUN_ID, ATTEMPT, SHA))
            self.assertEqual((item.job_id, item.artifact_id, item.artifact_digest),
                             (authenticated["job_id"], authenticated["artifact_id"], authenticated["artifact_digest"]))
            self.assertEqual(item.leaf_id, EXPECTED["expected_leaf_id"])
            self.assertEqual(item.source_candidate_fingerprint, JUMP_FINGERPRINT)
            self.assertEqual(dict(item.files), authenticated["files"])
            authenticated["files"].clear()
            self.assertIn("host-effect.json", item.files)
            with self.assertRaises(TypeError):
                item.files["host-effect.json"] = b"different"

        profiles = _profiles()
        profiles["linux"]["artifact_digest"] = "unbound ZIP digest"
        self._reject_before_cargo(profiles, "invalid authenticated host-effect archive metadata")
