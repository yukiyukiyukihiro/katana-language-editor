import json
from pathlib import Path
import subprocess
from unittest.mock import patch
import host_effect_join as join
from host_join_fixture import (
    RUN_ID, ATTEMPT, SHA, SOURCE_ARGS,
    EXPECTED, UNGROUP_FORMAT, TRANSFER_FORMAT, POSITION_FORMAT,
    _collapse_archive, _profiles, _jump_archive, _json_bytes,
)
from host_join_tabs import _transfer_profiles, _ungroup_profiles


class TabChecks:
    def reject_unrelated_archives(self):
        for other in (_jump_archive(), _collapse_archive()):
            with self.assertRaisesRegex(ValueError, "tab ungroup stage index"):
                join.validate_archive_shape(other, archive_format=UNGROUP_FORMAT)

    def check_position_binding(self, profiles):
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join, "_run_diagnostic") as rust):
            archives = join.collect_diagnostic_archives(
                RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, archive_format=POSITION_FORMAT, **EXPECTED)
        self.assertEqual(len(archives), 3)
        self.assertEqual(rust.call_count, 3)
        for call in rust.call_args_list:
            self.assertNotIn(join.TRANSFER_DIAGNOSTIC_MEMBER, call.args[1])
            self.assertIn("evidence/functional-source-binding.json", call.args[1])

    def reject_position_format(self, profiles):
        with patch.object(join.host_effect_github, "verify_all", return_value=profiles), \
                patch.object(join, "_run_diagnostic") as cargo, \
                self.assertRaisesRegex(ValueError, "selected diagnostic format"):
            join.collect_diagnostic_archives(
                RUN_ID, ATTEMPT, SHA, SOURCE_ARGS,
                archive_format=POSITION_FORMAT, **EXPECTED)
        cargo.assert_not_called()

    def reject_transfer_diagnostic(self, files):
        diagnostic = json.loads(files[join.TRANSFER_DIAGNOSTIC_MEMBER])
        diagnostic["groups_after"] = []
        with self.assertRaisesRegex(ValueError, "diagnostic schema"):
            join.validate_archive_shape({**files, join.TRANSFER_DIAGNOSTIC_MEMBER: _json_bytes(diagnostic)},
                                        archive_format=TRANSFER_FORMAT)

    def check_transfer_binding(self):
        profiles = _transfer_profiles()
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join, "_run_diagnostic") as rust):
            archives = join.collect_diagnostic_archives(
                RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, archive_format=TRANSFER_FORMAT, **EXPECTED)
        self.assertEqual(len(archives), 3)
        self.assertEqual(rust.call_count, 3)
        for call in rust.call_args_list:
            self.assertIn(join.TRANSFER_DIAGNOSTIC_MEMBER, call.args[1])

    def reject_ungroup_misbindings(self):
        self._reject_before_cargo(_profiles(), "selected diagnostic format", archive_format=UNGROUP_FORMAT)
        self._reject_before_cargo(_ungroup_profiles(), "selected diagnostic format")
        profiles = _ungroup_profiles()
        index = json.loads(profiles["linux"]["files"][join.INDEX_PATH])
        profiles["linux"]["files"][join.INDEX_PATH] = _json_bytes({**index, "input_origin": "native"})
        self._reject_before_cargo(profiles, "tab ungroup stage index", archive_format=UNGROUP_FORMAT)

    def check_ungroup_binding(self):
        profiles = _ungroup_profiles()
        args = RUN_ID, ATTEMPT, SHA, SOURCE_ARGS
        options = dict(EXPECTED, archive_format=UNGROUP_FORMAT)

        def check_rust(command, *, cwd, check):
            profile = next(key for key, runner in join.PROFILES.items() if runner == command[-1])
            files = profiles[profile]["files"]
            self.assertEqual(command[:8], ["cargo", "run", "--locked", "-p", "katana-parity-check",
                                           "--", "source-closure", "validate-host-effect-binding"])
            self.assertEqual(command[8:16], list(SOURCE_ARGS))
            self.assertEqual(cwd, join.ROOT)
            self.assertTrue(check)
            root = Path(command[command.index("--artifact-dir") + 1]).parent
            self.assertEqual(Path(command[command.index("--plan") + 1]), root / "host-effect-plan.json")
            self.assertEqual(Path(command[command.index("--record") + 1]), root / "host-effect.json")
            self.assertEqual({path.relative_to(root).as_posix(): path.read_bytes()
                              for path in root.rglob("*") if path.is_file()}, files)

        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join.subprocess, "run", side_effect=check_rust) as cargo):
            archives = join.collect_diagnostic_archives(*args, **options)
            self.assertEqual(tuple(archive.runner_profile for archive in archives), tuple(join.PROFILES))
            self.assertEqual([call.args[0][-1] for call in cargo.call_args_list], list(join.PROFILES.values()))
            self.assertEqual(join.verify_all(*args, **options), join.diagnostic_summary(archives))
            cargo.side_effect = [None, None, subprocess.CalledProcessError(1, "cargo")]
            with self.assertRaises(subprocess.CalledProcessError):
                join.verify_all(*args, **options)
