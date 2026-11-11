"""Synthetic docs2 source/raw mapping; not actual rustdoc observations."""

import unittest

from d2_native.docs import mapping, observed, receipt_rows
from d2_native.output import passed
from d2_native.vtwo_test_support import docs_fixture


class DocsContractTests(unittest.TestCase):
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
