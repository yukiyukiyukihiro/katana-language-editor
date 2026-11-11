"""Synthetic child bytes for pure producer/consumer tests, never runner evidence."""

from .app_unit_support import SHA, TOKEN, child
from .case_receipts import entry
from .native_cases import CASES
from .source import packed
from .test_support import frame_fixture


def case_bundle():
    raws = (packed(frame_fixture()) + b"\n", packed(child()) + b"\n")
    tokens = ("kle-d2-native-legacy-synthetic", TOKEN)
    entries = [entry(case, raw, SHA, 123, 2, token)
               for case, raw, token in zip(CASES, raws, tokens)]
    return entries, raws


def write_children(directory):
    (directory / "evidence").mkdir()
    _, raws = case_bundle()
    for case, raw in zip(CASES, raws):
        (directory / case["child_path"]).write_bytes(raw)


def metadata_fixture():
    root = "/synthetic/katana-language-editor"
    targets = [dict(name="kle-storybook" if c["kind"] == "bin" else c["target"], kind=[c["kind"]],
                    src_path=root + "/tools/kle-storybook/" + c["source"], test=True) for c in CASES]
    package = dict(id="synthetic-app-package", name="kle-storybook", targets=targets,
                   manifest_path=root + "/tools/kle-storybook/Cargo.toml",
                   features={"default": [],
                             "native-acceptance": ["katana-ui-core/native-ime-evidence"]})
    return dict(version=1, workspace_root=root, packages=[package], workspace_members=[package["id"]])
