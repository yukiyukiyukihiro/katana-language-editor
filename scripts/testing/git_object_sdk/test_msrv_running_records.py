"""Portable synthetic regressions for the copied Running-record parser."""

import json
from pathlib import Path
import unittest

from . import msrv_messages as PARSER

def cargo_shell_quote(value):
    return "'" + value.replace("'", "'\\''") + "'"


def running_record(description):
    env = "CARGO_PKG_DESCRIPTION=" + cargo_shell_quote(description)
    return ("    Running `" + env + " /toolchain/bin/rustc --crate-name sample "
            "--out-dir /tmp/out --emit metadata -C extra-filename=-abc src/lib.rs`\n").encode()


def descriptions():
    metadata_path = Path(__file__).resolve().parent / "prefixedsupport/resources/metadata.json"
    packages = json.loads(metadata_path.read_text(encoding="utf-8"))["packages"]
    return [package["description"] for package in packages
            if isinstance(package.get("description"), str)
            and ("\n" in package["description"] or "`" in package["description"])]


METADATA_CASE_IDS = (
    "metadata-00", "metadata-01", "metadata-02", "metadata-03", "metadata-04",
    "metadata-05", "metadata-06", "metadata-07", "metadata-08", "metadata-09",
    "metadata-10", "metadata-11", "metadata-12", "metadata-13", "metadata-14",
    "metadata-15", "metadata-16", "metadata-17", "metadata-18", "metadata-19",
    "metadata-20", "metadata-21", "metadata-22", "metadata-23", "metadata-24",
    "metadata-25", "metadata-26", "metadata-27", "metadata-28", "metadata-29",
    "metadata-30", "metadata-31", "metadata-32", "metadata-33", "metadata-34",
    "metadata-35", "metadata-36", "metadata-37", "metadata-38", "metadata-39",
    "metadata-40", "metadata-41", "metadata-42", "metadata-43", "metadata-44",
    "metadata-45", "metadata-46", "metadata-47", "metadata-48", "metadata-49",
    "metadata-50", "metadata-51", "metadata-52", "metadata-53", "metadata-54",
    "metadata-55", "metadata-56", "metadata-57", "metadata-58", "metadata-59",
    "metadata-60", "metadata-61", "metadata-62", "metadata-63", "metadata-64",
    "metadata-65", "metadata-66", "metadata-67", "metadata-68", "metadata-69",
    "metadata-70", "metadata-71", "metadata-72", "metadata-73",
)


class RunningRecordTests(unittest.TestCase):
    def test_saved_metadata_descriptions_synthetic_cargo_display_roundtrip(self):
        values = descriptions()
        self.assertEqual(sum("\n" in value for value in values), 57)
        self.assertEqual(sum("`" in value for value in values), 27)
        self.assertEqual(len(values), len(METADATA_CASE_IDS))
        for case_id in (
            "metadata-00", "metadata-01", "metadata-02", "metadata-03", "metadata-04",
            "metadata-05", "metadata-06", "metadata-07", "metadata-08", "metadata-09",
            "metadata-10", "metadata-11", "metadata-12", "metadata-13", "metadata-14",
            "metadata-15", "metadata-16", "metadata-17", "metadata-18", "metadata-19",
            "metadata-20", "metadata-21", "metadata-22", "metadata-23", "metadata-24",
            "metadata-25", "metadata-26", "metadata-27", "metadata-28", "metadata-29",
            "metadata-30", "metadata-31", "metadata-32", "metadata-33", "metadata-34",
            "metadata-35", "metadata-36", "metadata-37", "metadata-38", "metadata-39",
            "metadata-40", "metadata-41", "metadata-42", "metadata-43", "metadata-44",
            "metadata-45", "metadata-46", "metadata-47", "metadata-48", "metadata-49",
            "metadata-50", "metadata-51", "metadata-52", "metadata-53", "metadata-54",
            "metadata-55", "metadata-56", "metadata-57", "metadata-58", "metadata-59",
            "metadata-60", "metadata-61", "metadata-62", "metadata-63", "metadata-64",
            "metadata-65", "metadata-66", "metadata-67", "metadata-68", "metadata-69",
            "metadata-70", "metadata-71", "metadata-72", "metadata-73",
        ):
            value = values[METADATA_CASE_IDS.index(case_id)]
            with self.subTest(case_id=case_id):
                parsed = PARSER.running(running_record(value))
                self.assertEqual(parsed[0]["env"]["CARGO_PKG_DESCRIPTION"], value)
                raw = running_record(value).decode("utf-8")
                expected_raw = raw[len("    Running `"):-2]
                self.assertEqual(parsed[0]["raw"], expected_raw)

    def test_quoted_running_text_stays_in_one_record(self):
        description = "first line\nRunning `not a new record`\nlast"
        parsed = PARSER.running(running_record(description))
        self.assertEqual(len(parsed), 1)
        self.assertEqual(parsed[0]["env"]["CARGO_PKG_DESCRIPTION"], description)

    def test_invalid_multiline_outside_quotes_remains_rejected(self):
        raw = b"    Running `/toolchain/bin/rustc\n--version`\n"
        with self.assertRaises(ValueError):
            PARSER.running(raw)

    def test_rejects_bad_delimiters_eof_injection_crlf_nul_and_caps(self):
        cases = (
            b" Running `/toolchain/bin/rustc` ; /bin/sh\n",
            b" Running `/toolchain/bin/rustc\n",
            b" Running `/toolchain/bin/rustc\r`\n",
            b" Running `/toolchain/bin/rustc\x00`\n",
            b" Running `/toolchain/bin/rustc`\r\n",
            b" Running `CARGO_PKG_DESCRIPTION='unclosed /toolchain/bin/rustc`\n",
            b' Running `CARGO_PKG_DESCRIPTION="escaped\\\nnewline" /toolchain/bin/rustc`\n',
            b" Running `" + b"x" * (1024 * 1024 + 1) + b"`\n",
        )
        case_ids = ("shell-tail", "unterminated", "quoted-cr", "nul", "crlf",
                    "unclosed-quote", "escaped-newline", "record-cap")
        self.assertEqual(len(cases), len(case_ids))
        for case_id in case_ids:
            raw = cases[case_ids.index(case_id)]
            with self.subTest(case_id=case_id), self.assertRaises(ValueError):
                PARSER.running(raw)

    def test_running_marker_requires_exact_ascii_space_and_backtick(self):
        cases = (
            b" Running`/toolchain/bin/rustc`\n",
            b" Running  `/toolchain/bin/rustc`\n",
            b" Running\t`/toolchain/bin/rustc`\n",
            b" Running\r`/toolchain/bin/rustc`\n",
            b" Running\v`/toolchain/bin/rustc`\n",
            b" Running\f`/toolchain/bin/rustc`\n",
        )
        case_ids = ("missing-space", "double-space", "tab", "cr", "vt", "ff")
        for case_id in case_ids:
            raw = cases[case_ids.index(case_id)]
            with self.subTest(case_id=case_id), self.assertRaises(ValueError):
                PARSER.running(raw)

    def test_leading_indent_remains_accepted(self):
        parsed = PARSER.running(b" \t  Running `/toolchain/bin/rustc`\n")
        self.assertEqual(parsed[0]["program"], "/toolchain/bin/rustc")

    def test_unicode_leading_whitespace_remains_accepted(self):
        prefixes = {"nbsp": "\u00a0", "em-space": "\u2003", "file-separator": "\u001c"}
        for case_id in ("nbsp", "em-space", "file-separator"):
            with self.subTest(case_id=case_id):
                prefix = prefixes[case_id]
                parsed = PARSER.running((prefix + "Running `/toolchain/bin/rustc`\n").encode())
                self.assertEqual(parsed[0]["program"], "/toolchain/bin/rustc")

    def test_closing_backtick_allows_only_lf_or_input_end(self):
        cases = (
            b" Running `/toolchain/bin/rustc` \n",
            b" Running `/toolchain/bin/rustc`\t\n",
            b" Running `/toolchain/bin/rustc` \t",
        )
        case_ids = ("space-tail", "tab-tail-lf", "tab-tail-eof")
        for case_id in case_ids:
            raw = cases[case_ids.index(case_id)]
            with self.subTest(case_id=case_id), self.assertRaisesRegex(ValueError, "trailing data"):
                PARSER.running(raw)
        self.assertEqual(PARSER.running(b" Running `/toolchain/bin/rustc`")[0]["program"],
                         "/toolchain/bin/rustc")

    def test_quote_outside_escaped_backtick_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "escaped backtick"):
            PARSER.running(b" Running `\\`/toolchain/bin/rustc`\n")

    def test_rejects_non_utf8_and_dangling_escape_at_eof(self):
        cases = (
            b" Running `/toolchain/bin/rustc\xff`\n",
            b" Running `/toolchain/bin/rustc" + b"\\",
        )
        case_ids = ("invalid-utf8", "dangling-escape")
        for case_id in case_ids:
            raw = cases[case_ids.index(case_id)]
            with self.subTest(case_id=case_id), self.assertRaises(ValueError):
                PARSER.running(raw)

    def test_double_quoted_lf_backtick_and_escaped_quote_are_data(self):
        command = b'CARGO_PKG_DESCRIPTION="line\n`quote\\" and \\\\ slash" /toolchain/bin/rustc'
        parsed = PARSER.running(b" Running `" + command + b"`\n")
        self.assertEqual(parsed[0]["raw"], command.decode("utf-8"))
        self.assertEqual(parsed[0]["env"]["CARGO_PKG_DESCRIPTION"], 'line\n`quote" and \\ slash')

    def test_quoted_cr_remains_explicitly_rejected(self):
        with self.assertRaisesRegex(ValueError, "CR"):
            PARSER.running(b" Running `A='before\r after' /toolchain/bin/rustc`\n")

    def test_record_size_exact_cap_is_accepted(self):
        prefix = b"/toolchain/bin/rustc "
        command = prefix + b"x" * (1024 * 1024 - len(prefix))
        parsed = PARSER.running(b" Running `" + command + b"`\n")
        self.assertEqual(len(parsed[0]["raw"]), 1024 * 1024)

    def test_stream_size_exact_cap_is_accepted(self):
        record = b" Running `/toolchain/bin/rustc`\n"
        raw = record + b"\n" * (16 * 1024 * 1024 - len(record))
        self.assertEqual(len(PARSER.running(raw)), 1)

    def test_nonrunning_lines_are_scanned_without_suffix_materialization(self):
        raw = b"\n" * (1024 * 1024) + b" Running `/toolchain/bin/rustc`\n"
        self.assertEqual(PARSER.running(raw)[0]["program"], "/toolchain/bin/rustc")

    def test_record_count_exact_cap_is_accepted(self):
        raw = b" Running `/toolchain/bin/rustc`\n" * 4096
        self.assertEqual(len(PARSER.running(raw)), 4096)

    def test_rejects_total_input_and_record_count_caps(self):
        with self.assertRaisesRegex(ValueError, "oversized"):
            PARSER.running(b"x" * (16 * 1024 * 1024 + 1))
        too_many = b" Running `/toolchain/bin/rustc`\n" * 4097
        with self.assertRaisesRegex(ValueError, "too many Running records"):
            PARSER.running(too_many)

    def test_preserves_existing_program_flags_and_environment_rejections(self):
        cases = (
            b" Running `RUSTFLAGS=-Dwarnings /toolchain/bin/rustc`\n",
            b" Running `RUSTC_WRAPPER=/tmp/wrapper /toolchain/bin/rustc`\n",
            b" Running `A=1 A=2 /toolchain/bin/rustc`\n",
            b" Running `relative-rustc`\n",
            b" Running `unknown-marker /toolchain/bin/rustc`\n",
        )
        case_ids = ("rustflags", "wrapper", "duplicate-env", "relative-program", "unknown-program")
        for case_id in case_ids:
            raw = cases[case_ids.index(case_id)]
            with self.subTest(case_id=case_id), self.assertRaises(ValueError):
                PARSER.running(raw)


if __name__ == "__main__":
    unittest.main()
