import unittest

from parity_test_log import observed_failures, parse_full, parse_listing


UNIT = "unittests src/main.rs"
INTEGRATION = "tests/egui_reference_delete.rs"
EXPECTED = {UNIT: {"unit::slow", "unit::quick"}, INTEGRATION: {"delete"}}
UNIT_HEADER = b"     Running unittests src/main.rs (/tmp/target/debug/deps/katana_parity_check-ab)\n"
INTEGRATION_HEADER = (
    b"     Running tests/egui_reference_delete.rs (/tmp/target/debug/deps/egui_reference_delete-ab)\n"
)
PRELUDE = (
    b"   Compiling cfg-if v1.0.5\n"
    b"    Finished `test` profile [unoptimized + debuginfo] target(s) in 3m 00s\n"
)
COUNTS = b"0 ignored; 0 measured; 0 filtered out; finished in 0.42s\n"
FIRST = UNIT_HEADER + b"\nrunning 2 tests\ntest unit::slow ... ok\ntest unit::quick ... ok\n"
SECOND = INTEGRATION_HEADER + b"\nrunning 1 test\ntest delete ... ok\n"
FIRST_END = b"\ntest result: ok. 2 passed; 0 failed; " + COUNTS + b"\n"
SECOND_END = b"\ntest result: ok. 1 passed; 0 failed; " + COUNTS + b"\n"
FULL = PRELUDE + FIRST + FIRST_END + SECOND + SECOND_END
FAILED_ROW = b"test unit::slow ... FAILED\n"
DETAIL = b"---- unit::slow stdout ----\n\nthread 'unit::slow' panicked at src/main.rs:1:1:\n"
FAILED_END = (
    b"\nfailures:\n\n" + DETAIL + b"assertion failed\n\n\nfailures:\n"
    b"    unit::slow\n\ntest result: FAILED. 1 passed; 1 failed; " + COUNTS + b"\n"
)
FAIL_FAST = PRELUDE + FIRST.replace(b"test unit::slow ... ok\n", FAILED_ROW) + FAILED_END
UNIT_TRAILER = b"error: test failed, to rerun pass `-p katana-parity-check --bin katana-parity-check`\n"
ONE_TARGET = b"error: 1 target failed:\n    `-p katana-parity-check --bin katana-parity-check`\n"


class FullLogTests(unittest.TestCase):
    def test_complete_success_has_empty_list_for_each_harness(self):
        self.assertEqual(parse_full(FULL, EXPECTED), {UNIT: [], INTEGRATION: []})

    def test_complete_failure_reconciles_rows_index_summary_and_trailer(self):
        log = FAIL_FAST + UNIT_TRAILER + SECOND + SECOND_END + ONE_TARGET
        self.assertEqual(parse_full(log, EXPECTED), {UNIT: ["unit::slow"], INTEGRATION: []})

    def test_intermediate_hint_requires_the_final_target_trailer(self):
        prefix = FAIL_FAST + UNIT_TRAILER + SECOND + SECOND_END
        for trailer in (b"", ONE_TARGET.split(b"\n")[0] + b"\n",
                        ONE_TARGET.replace(b"--bin katana-parity-check", b"--test egui_reference_delete")):
            with self.subTest(trailer=trailer), self.assertRaises(ValueError):
                parse_full(prefix + trailer, EXPECTED)

    def test_complete_failure_without_detail_or_cargo_trailer(self):
        log = FAIL_FAST.replace(DETAIL + b"assertion failed\n\n\nfailures:\n", b"")
        self.assertEqual(parse_full(log + SECOND + SECOND_END, EXPECTED)[UNIT], ["unit::slow"])

    def test_two_failed_harnesses_match_cargo_target_trailer(self):
        second = SECOND.replace(b"... ok", b"... FAILED")
        end = b"\nfailures:\n\nfailures:\n    delete\n\ntest result: FAILED. 0 passed; 1 failed; " + COUNTS
        trailer = (
            b"error: 2 targets failed:\n"
            b"    `-p katana-parity-check --bin katana-parity-check`\n"
            b"    `-p katana-parity-check --test egui_reference_delete`\n"
        )
        self.assertEqual(parse_full(FAIL_FAST + second + end + trailer, EXPECTED),
                         {UNIT: ["unit::slow"], INTEGRATION: ["delete"]})

    def test_accepts_crlf_and_slow_notice_only_for_listed_test(self):
        log = FULL.replace(b"test unit::slow ... ok", b"test unit::slow has been running for over 60 seconds\n"
                           b"test unit::slow ... ok")
        self.assertEqual(parse_full(log.replace(b"\n", b"\r\n"), EXPECTED)[UNIT], [])

    def test_rejects_noncomplete_and_inconsistent_reports(self):
        for label, log in {
            "empty": b"",
            "fail-fast": FAIL_FAST + UNIT_TRAILER,
            "interrupted": FULL[:FULL.index(b"test delete") + len(b"test delete ... o")],
            "missing test": FULL.replace(b"test delete ... ok\n", b""),
            "duplicate test": FULL.replace(b"unit::quick", b"unit::slow"),
            "unknown test": FULL.replace(b"unit::quick", b"unit::foreign"),
            "ignored": FULL.replace(b"test delete ... ok", b"test delete ... ignored"),
            "filtered": FULL.replace(b"0 filtered out", b"1 filtered out"),
            "measured": FULL.replace(b"0 measured", b"1 measured"),
            "count": FULL.replace(b"running 2 tests", b"running 3 tests"),
            "summary": FULL.replace(b"2 passed", b"1 passed"),
            "missing summary": FULL.removesuffix(SECOND_END),
            "duplicate harness": FULL + SECOND + SECOND_END,
            "unknown harness": FULL.replace(INTEGRATION_HEADER, b"     Running tests/other.rs (/tmp/other)\n"),
            "incomplete trailer": FULL + b"erro",
            "error after success": FULL + UNIT_TRAILER,
            "unknown slow ID": FULL.replace(b"test delete ... ok", b"test foreign has been running for over 60 seconds\n"
                                           b"test delete ... ok"),
        }.items():
            with self.subTest(label=label), self.assertRaises(ValueError):
                parse_full(log, EXPECTED)

    def test_rejects_inconsistent_failure_records(self):
        log = FAIL_FAST + SECOND + SECOND_END
        for old, new in [
            (b"    unit::slow\n", b"    unit::quick\n"),
            (b"    unit::slow\n", b"    unit::slow\n    unit::slow\n"),
            (b"---- unit::slow stdout ----", b"---- unit::quick stdout ----"),
            (b"test result: FAILED.", b"test result: ok."),
            (b"assertion failed\n", INTEGRATION_HEADER),
        ]:
            with self.subTest(replacement=new), self.assertRaises(ValueError):
                parse_full(log.replace(old, new), EXPECTED)

    def test_requires_both_expected_listings(self):
        with self.assertRaises(ValueError):
            parse_full(FULL, {UNIT: EXPECTED[UNIT]})


class ListingTests(unittest.TestCase):
    def test_complete_listing_requires_no_cargo_wrapper_or_signature(self):
        self.assertEqual(parse_listing(b"mod_a::slow: test\nquick: test\n\n2 tests, 0 benchmarks\n"),
                         {"mod_a::slow", "quick"})
        self.assertEqual(parse_listing(b"quick: test\r\n\r\n1 test, 0 benchmarks\r\n"), {"quick"})
        self.assertEqual(parse_listing(b"0 tests, 0 benchmarks\n"), set())

    def test_rejects_nonlisting_or_incomplete_records(self):
        for log in (
            b"", b"quick: test\n", b"quick: test\n\n1 test, 0 benchmarks",
            b"quick: test\nquick: test\n\n2 tests, 0 benchmarks\n",
            b"quick: benchmark\n\n0 tests, 1 benchmark\n", b"0 tests, 1 benchmark\n",
            b"quick: test\n\n2 tests, 0 benchmarks\n", b"quick: test\n\n1 tests, 0 benchmarks\n",
            b"quick: test\n\n1 test, 0 benchmarks\ntrailer\n",
            b"quick: test\n\n1 test, 0 benchmarks\n\n", UNIT_HEADER + b"0 tests, 0 benchmarks\n",
            b"quick: test\n\n1 test, 0 benchmarks\nsecond: test\n",
            b"malformed id: test\n\n1 test, 0 benchmarks\n",
        ):
            with self.subTest(log=log), self.assertRaises(ValueError):
                parse_listing(log)


class ObservedFailuresTests(unittest.TestCase):
    def test_ignored_and_filtered_records_do_not_hide_later_failures(self):
        ignored = FAIL_FAST.replace(b"test unit::quick ... ok", b"test unit::quick ... ignored, reason")
        ignored = ignored.replace(b"1 passed; 1 failed; 0 ignored", b"0 passed; 1 failed; 1 ignored")
        ignored = ignored.replace(b"0 filtered out", b"1 filtered out")
        second = INTEGRATION_HEADER + b"\nrunning 1 test\ntest delete - should panic ... FAILED\n"
        self.assertEqual(observed_failures(ignored + second),
                         {UNIT: ["unit::slow"], INTEGRATION: ["delete"]})

    def test_retains_deduplicated_failure_before_interruption(self):
        prefix = PRELUDE + UNIT_HEADER + b"\nrunning 2 tests\n" + FAILED_ROW * 2
        log = prefix + b"test unit::quick ... FAILED"
        self.assertEqual(observed_failures(log), {UNIT: ["unit::slow"]})
        with self.assertRaises(ValueError):
            parse_full(log, EXPECTED)

    def test_retains_observations_from_both_harnesses(self):
        second = INTEGRATION_HEADER + b"\nrunning 1 test\ntest delete ... FAILED\n"
        self.assertEqual(observed_failures(FAIL_FAST + UNIT_TRAILER + second),
                         {UNIT: ["unit::slow"], INTEGRATION: ["delete"]})

    def test_does_not_promote_diagnostic_output_into_observations(self):
        log = FAIL_FAST.replace(b"assertion failed\n", INTEGRATION_HEADER + b"\nrunning 1 test\n"
                                b"test fabricated ... FAILED\n")
        self.assertEqual(observed_failures(log), {UNIT: ["unit::slow"]})
        self.assertEqual(observed_failures(FAILED_ROW), {})
        self.assertEqual(observed_failures(UNIT_HEADER + FAILED_ROW), {})
        self.assertEqual(observed_failures(UNIT_HEADER.replace(b"src/main.rs", b"src/lib.rs")
                                           + b"running 1 test\n" + FAILED_ROW), {})

    def test_empty_observation_does_not_imply_success(self):
        self.assertEqual(observed_failures(FULL), {})
        self.assertEqual(observed_failures(FIRST), {})
        with self.assertRaises(ValueError):
            parse_full(FIRST, EXPECTED)
