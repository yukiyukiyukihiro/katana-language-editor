import unittest

from reviewed_references import CANONICAL, ROOT, verify


class ReviewedReferencesTests(unittest.TestCase):
    def test_edited_ledger_or_requirements_need_independent_review(self):
        ledger = (CANONICAL / "reviewed_file_references.json").read_bytes()
        pin = (CANONICAL / "role_contract/reviewed_file_references.sha256").read_bytes()
        document = (ROOT / "docs/v0-1-0-editor-requirements.md").read_bytes()
        verify(ledger, pin, document)
        with self.assertRaisesRegex(ValueError, "approved SHA-256"):
            verify(ledger + b" ", pin, document)
        with self.assertRaisesRegex(ValueError, "approved SHA-256"):
            verify(ledger, pin + b"\n", document)
        marker = b"| `diagnostic.docs-request` |"
        self.assertEqual(document.count(marker), 1)
        with self.assertRaisesRegex(ValueError, "diagnostic.docs-request"):
            verify(ledger, pin, document.replace(marker, marker + b" "))
        row = next(line for line in document.splitlines(keepends=True) if line.startswith(marker))
        verify(ledger, pin, document + row)
        with self.assertRaisesRegex(ValueError, "diagnostic.docs-request"):
            verify(ledger, pin, document.replace(row, row + row))
        with self.assertRaisesRegex(ValueError, "diagnostic.docs-request"):
            verify(ledger, pin, document.replace(row, row + marker + b" modified |\n"))
