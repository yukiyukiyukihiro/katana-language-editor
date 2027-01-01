"""実行イメージと過去の原本を同じ入力から復元する際の改変検出。"""

from hashlib import sha256
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/testing"))

from git_object_sdk.prefixedsupport.controller_archive import IMAGES, regular
from git_object_sdk.prefixedsupport.controller_images import ENTRIES, image

SDK = ROOT / "scripts/testing/git_object_sdk"
ORIGINAL = SDK / "prefixedsupport/resources/normal-entry-v4/original-run.sh.data"


def entry(name):
    return ORIGINAL if name == ORIGINAL.name else SDK / "controller" / name


class ImageTests(unittest.TestCase):
    def test_exact_once_for_entry_and_every_section(self):
        self.assertEqual(set(IMAGES), set(ENTRIES))
        for name, (_, expected, sections) in IMAGES.items():
            seen = []

            def read(path):
                seen.append(path.name)
                return regular(path)

            raw = image(entry(name), expected, read=read)
            self.assertEqual(seen, [name] + [part for part, _ in sections])
            self.assertEqual(sha256(raw).hexdigest(), expected)
            with self.assertRaisesRegex(ValueError, "caller contract"):
                image(entry(name), "0" * 64)

    def test_changed_driver_or_section_is_rejected(self):
        for name, (_, _, sections) in IMAGES.items():
            for target in [name] + [part for part, _ in sections]:
                def changed(path):
                    return regular(path) + (b" " if path.name == target else b"")

                with self.subTest(entry=name, member=target), self.assertRaisesRegex(ValueError, "changed"):
                    image(entry(name), read=changed)

    def test_reject_extra_missing_swapped_and_redirected_members(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            path = root / "controller" / "frame_guard.py"
            path.parent.mkdir()
            path.write_bytes(entry(path.name).read_bytes())
            folder = root / "controller_sections" / path.stem
            folder.mkdir(parents=True)
            members = [folder / name for name, _ in IMAGES[path.name][2]]
            with self.assertRaisesRegex(ValueError, "inventory"):
                image(path)
            for member in members:
                member.write_bytes((SDK / member.relative_to(root)).read_bytes())
            self.assertEqual(image(path), image(entry(path.name)))
            extra = folder / "unexpected.inc"
            extra.touch()
            with self.assertRaisesRegex(ValueError, "inventory"):
                image(path)
            extra.unlink()
            first, second = members[:2]
            first.write_bytes(second.read_bytes())
            with self.assertRaisesRegex(ValueError, "section changed"):
                image(path)
            first.unlink()
            first.symlink_to(SDK / first.relative_to(root))
            with self.assertRaisesRegex(ValueError, "regular input"):
                image(path)
