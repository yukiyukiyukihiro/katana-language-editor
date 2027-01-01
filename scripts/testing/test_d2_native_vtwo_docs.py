"""Synthetic docs2 source/raw mapping; not actual rustdoc observations."""

import unittest

from d2_native.docs import mapping, observed, receipt_rows
from d2_native.output import inventory, passed
from d2_native.vtwo_test_support import docs_fixture


HEADER = b"   Doc-tests kle_storybook_host\n"
FOOTER = b"all doctests ran in 2.12s; merged doctests compilation took 0.68s\n"
SUMMARY = b"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.1s\n"
ONE = b"src/one.rs - item (line 1)"
TWO = b"src/two.rs - item (line 2)"
LISTS = HEADER + ONE + b": test\n1 test, 0 benchmarks\n" + TWO + b": test\n1 test, 0 benchmarks\n" + FOOTER
PRETTY = HEADER + ONE + b": test\n\n1 test, 0 benchmarks\n" + TWO + b": test\n\n1 test, 0 benchmarks\n"
FIRST = b"running 1 test\ntest " + ONE + b" - compile ... ok\n" + SUMMARY
SECOND = b"running 1 test\ntest " + TWO + b" - compile fail ... ok\n" + SUMMARY
RUNS = HEADER + FIRST + SECOND + FOOTER


class DocsContractTests(unittest.TestCase):
    def test_merged_and_individual_sections_keep_both_ids(self):
        expected = {("doc:kle_storybook_host", name.decode()) for name in (ONE, TWO)}
        self.assertEqual(set(inventory(LISTS, 0)), expected)
        self.assertEqual(set(inventory(PRETTY, 0)), expected)
        self.assertEqual(set(inventory(PRETTY + FOOTER, 0)), expected)
        self.assertEqual(passed(RUNS, 0, expected), expected)
        self.assertEqual(passed(HEADER + SECOND, 0, {("doc:kle_storybook_host", TWO.decode())}),
                         {("doc:kle_storybook_host", TWO.decode())})

    def test_split_inventory_rejects_malformed_sections(self):
        shifted = LISTS.replace(b"1 test", b"0 tests", 1).replace(b"1 test,", b"2 tests,")
        shifted_pretty = PRETTY.replace(b"1 test", b"0 tests", 1).replace(b"1 test,", b"2 tests,")
        for raw in (shifted, LISTS.replace(TWO, ONE), LISTS.replace(FOOTER, b""),
                    shifted_pretty, PRETTY.replace(TWO, ONE), PRETTY.replace(ONE, b"other"),
                    PRETTY.replace(b"\n\n", b"\n", 1), PRETTY + b"all doctests ran in ?\n",
                    PRETTY.replace(b"0 benchmarks", b"1 benchmark", 1), PRETTY + b"extra\n",
                    PRETTY + b"0 tests, 0 benchmarks\n", PRETTY + ONE + b": test\n",
                    PRETTY.replace(HEADER, b"     Running tests (target/test)\n"),
                    LISTS.replace(b"0 benchmarks", b"1 benchmark", 1), LISTS + FOOTER,
                    LISTS.replace(HEADER, b"     Running tests (target/test)\n"),
                    LISTS.replace(FOOTER, b"0 tests, 0 benchmarks\n" + FOOTER)):
            with self.assertRaises(ValueError):
                inventory(raw, 0)

    def test_split_execution_rejects_malformed_sections(self):
        expected = set(inventory(LISTS, 0))
        shifted = RUNS.replace(b"1 passed", b"0 passed", 1).replace(b"1 passed", b"2 passed")
        for raw in (shifted, RUNS.replace(TWO, ONE), RUNS.replace(FIRST, b""),
                    RUNS.replace(FOOTER, b""), RUNS.replace(b"running 1 test", b"running 2 tests"),
                    RUNS.replace(b"0 filtered", b"1 filtered"), RUNS.replace(b"ok\n", b"ignored\n"),
                    RUNS + SECOND, RUNS.replace(SECOND, SECOND + SECOND), RUNS.replace(SUMMARY, b"", 1)):
            with self.assertRaises(ValueError):
                passed(raw, 0, expected)

    def test_two_fingerprints_owner_and_raw_ids(self):
        manifest, raw = docs_fixture()
        required = mapping(manifest, raw)
        self.assertEqual(len(required), 2)
        observed(required, required, required)
        self.assertEqual(receipt_rows(required, required, required, True)["executed"], True)

    def test_one_or_both_fences_deleted(self):
        manifest, raw = docs_fixture()
        for count in (1, 2):
            changed = raw
            for row in manifest["fences"][:count]:
                changed = changed.replace(row["source_text"].encode(), b"")
            with self.assertRaises(ValueError):
                mapping(manifest, changed)

    def test_regular_doc_or_wrong_owner_not_replacement(self):
        manifest, raw = docs_fixture()
        for changed in (raw.replace(b"```compile_fail", b"```rust"),
                        raw.replace(b"pub struct WorkspaceEffectLog", b"pub struct OtherOwner")):
            with self.assertRaises(ValueError):
                mapping(manifest, changed)

    def test_two_wrong_ids_or_missing_one_rejected(self):
        manifest, raw = docs_fixture()
        required = mapping(manifest, raw)
        unrelated = {("doc:kle_storybook_host", "unrelated a"), ("doc:kle_storybook_host", "unrelated b")}
        for listed, result in ((unrelated, unrelated), (required, {next(iter(required))}), (set(), set())):
            with self.assertRaises(ValueError):
                observed(required, listed, result)

    def test_ignored_or_failed_doc_raw_rejected(self):
        manifest, raw = docs_fixture()
        required = mapping(manifest, raw)
        target, name = sorted(required)[0]
        output = ("   Doc-tests kle_storybook_host\ntest " + name + " ... ignored\n"
                  "test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.1s\n").encode()
        for code in (0, 1):
            with self.assertRaises(ValueError):
                passed(output, code, {(target, name)})

    def test_native_does_not_claim_doc_execution(self):
        manifest, raw = docs_fixture()
        record = receipt_rows(mapping(manifest, raw), set(), set(), False)
        self.assertIs(record["executed"], False)
        self.assertEqual(record["listed_ids"], [])
        self.assertEqual(record["passed_ids"], [])

    def test_other_doctests_are_preserved(self):
        manifest, raw = docs_fixture()
        required = mapping(manifest, raw)
        all_docs = required | {("doc:other", "other doctest")}
        observed(required, all_docs, all_docs)
        self.assertEqual(len(receipt_rows(required, all_docs, all_docs, True)["passed_ids"]), 3)
