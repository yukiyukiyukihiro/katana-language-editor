"""封印対象の入口と実行用バイトを照合する。"""

from hashlib import sha256

from .controller_archive import IMAGES, assemble, regular

ENTRIES = {
    "frame_guard.py": "0b7ca0d59cc9635709b91143c809e68ef6ae66aae129a536e70eb311997ede00",
    "measure.py": "00482cc3b9313e30ccc477b5d6dbef31440b578e0d0dbb921cd8985b525c0d70",
    "owned_control.py": "08780eb352f7b52eceb3c9a4c70d3d713836534ffeac848f1d9397000c8bb42b",
    "resolver_run.sh": "3271a488ac0bf25f41cdda8b44f127ba4ac48126526847ea007ca4eeda932252",
    "run.sh": "3271a488ac0bf25f41cdda8b44f127ba4ac48126526847ea007ca4eeda932252",
    "original-run.sh.data": "68914f7d6447ae00c8a5c2495017540eb5dec2b6c8cdcdd80375519b8482812c",
}


def image(path, expected=None, *, read=regular):
    raw = read(path)
    if path.name in ENTRIES and sha256(raw).hexdigest() != ENTRIES[path.name]:
        raise ValueError("controller entry changed: " + path.name)
    # 検査した入口は再読込しない。封印処理では部品も同じ制約の reader で読む。
    return assemble(path, lambda member: raw if member == path else read(member), expected)


def fixture_members(entry):
    yield entry, regular(entry)
    if entry.name in IMAGES:
        for member, _ in IMAGES[entry.name][2]:
            part = entry.parents[1] / "controller_sections" / entry.stem / member
            yield part, regular(part)
