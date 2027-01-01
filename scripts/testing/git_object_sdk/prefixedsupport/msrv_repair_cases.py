"""実行環境とコンパイル対象の修復回帰。"""

from pathlib import Path
import tempfile

from .. import test_msrv_verifier as old
from ..test_msrv_verifier import CaptureFixture
from .msrv_fixtures import runtime_directory
from .msrv_repair_inputs import add_test


def setUp(self):
    self.temp = tempfile.TemporaryDirectory(dir=runtime_directory(old.REPO))
    self.addCleanup(self.temp.cleanup)
    self.f = CaptureFixture(Path(self.temp.name))


def accepted(self):
    self.f.save_check()
    result = self.f.verify()
    self.assertEqual(result["state"], "accepted", result)
    self.assertEqual(len(result["units"]), len(self.f.plan["units"]))
    self.assertEqual(result["audit"]["unknown_msrv"], ["sample-lib@1.0.0:metadata"])
    self.assertTrue(all("compiled_at_root_msrv" not in u for u in result["ancillary_units"]))
    return result


def pending(self):
    self.f.save_check()
    result = self.f.verify()
    self.assertEqual(result["state"], "pending", result)
    self.assertEqual(result["units"], [])
    self.assertTrue(result["errors"])


def empty_encoded_flags_normal_cargo_positive(self):
    self.f.invocations[0][0]["CARGO_ENCODED_RUSTFLAGS"] = ""
    result = self.accepted()
    self.assertEqual(result["units"][0]["invocation"]["env"]["CARGO_ENCODED_RUSTFLAGS"], "")


def relative_workspace_consumer_positive_preserves_original(self):
    args = self.f.invocations[-1][1]
    args[3] = "tools/katana-parity-check/src/main.rs"
    result = self.accepted()
    invocation = result["consumer"]["invocation"]
    self.assertEqual(invocation["original_input"], args[3])
    self.assertEqual(invocation["input"], self.f.plan["consumer"]["target"]["src_path"])
    self.assertIn(args[3], invocation["args"])


def wrong_observed_cwd_negative(self):
    self.f.capture["cwd"] = str(self.f.root)
    self.pending()


def missing_observed_cwd_negative(self):
    del self.f.capture["cwd"]
    self.pending()


def relative_source_symlink_negative(self):
    workspace = Path(self.f.capture["cwd"])
    (workspace / "alias").symlink_to(workspace / "tools", target_is_directory=True)
    self.f.invocations[-1][1][3] = "alias/katana-parity-check/src/main.rs"
    self.pending()


def multiple_relative_inputs_negative(self):
    self.f.invocations[-1][1].append("tools/katana-parity-check/src/main.rs")
    self.pending()


def test_without_crate_type_positive(self):
    add_test(self.f)
    result = self.accepted()
    self.assertEqual(len(result["ancillary_units"]), 1)
    self.assertNotIn("--crate-type", result["ancillary_units"][0]["invocation"]["options"])


def consumer_test_without_crate_type_positive(self):
    add_test(self.f, consumer=True)
    self.assertEqual(len(self.accepted()["ancillary_units"]), 1)


def test_cannot_replace_required_normal_library(self):
    add_test(self.f)
    del self.f.artifacts[0]
    del self.f.invocations[0]
    self.pending()


def test_cannot_replace_required_normal_consumer(self):
    add_test(self.f, consumer=True)
    del self.f.artifacts[1]
    del self.f.invocations[1]
    self.pending()


def normal_without_crate_type_negative(self):
    args = self.f.invocations[0][1]
    index = args.index("--crate-type")
    del args[index:index + 2]
    self.pending()


def uncatalogued_test_negative(self):
    add_test(self.f)
    self.f.plan["ancillary_catalog"] = []
    self.pending()


def test_wrong_output_negative(self):
    add_test(self.f)
    self.f.artifacts[-1]["filenames"] = self.f.artifacts[0]["filenames"][:]
    self.pending()
