import os
import pathlib
import shlex
import subprocess
import unittest


ROOT = pathlib.Path(__file__).resolve().parents[2]
RTK_DISCOVERY = "`command -v rtk 2> /dev/null || true` "


def cargo_arguments(line):
    if line.startswith(RTK_DISCOVERY):
        line = line[len(RTK_DISCOVERY):]
    arguments = shlex.split(line)
    if arguments and pathlib.Path(arguments[0]).name == "rtk":
        arguments = arguments[1:]
        if arguments and arguments[0] == "proxy":
            arguments = arguments[1:]
    if not arguments or arguments[0] != "cargo":
        raise ValueError("unexpected update command")
    return arguments[1:]


def dry_run(recipe):
    environment = os.environ.copy()
    environment.pop("KATANA_REPO", None)
    environment["NO_COLOR"] = "1"
    result = subprocess.run(
        ["just", "--dry-run", recipe], cwd=ROOT, env=environment,
        text=True, capture_output=True, check=True, timeout=30,
    )
    if result.stdout:
        raise ValueError("unexpected dry-run stdout")
    return [cargo_arguments(line) for line in result.stderr.splitlines() if line.strip()]


class UpdateRecipeTests(unittest.TestCase):
    def test_update_without_katana_repo_keeps_all_packages_compatible(self):
        self.assertEqual(dry_run("update"), [
            ["upgrade", "--compatible", "allow", "--incompatible", "ignore"],
            ["update"],
        ])

    def test_safe_update_without_katana_repo_updates_only_the_lock(self):
        self.assertEqual(dry_run("update-safe"), [["update"]])

    def test_parser_rejects_non_cargo_commands_instead_of_dropping_them(self):
        for line in ("echo cargo update", "touch unexpected", "rtk echo cargo update", "",
                     "`command -v rtk; touch unexpected` cargo update"):
            with self.subTest(line=line), self.assertRaises(ValueError):
                cargo_arguments(line)

    def test_parser_preserves_all_arguments_with_supported_rtk_prefixes(self):
        for prefix in ("", "/opt/bin/rtk ", "/opt/bin/rtk proxy ", RTK_DISCOVERY):
            self.assertEqual(cargo_arguments(prefix + "cargo update --locked"),
                             ["update", "--locked"])


if __name__ == "__main__":
    unittest.main()
