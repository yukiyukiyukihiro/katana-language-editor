//! Synthetic canonical authority の単体回帰。native 実行・provenance の証明ではない。

#[path = "tests/authority.rs"]
mod authority;
#[path = "tests/branches.rs"]
mod branches;
#[path = "tests/capture.rs"]
mod capture;
#[path = "tests/completeness.rs"]
mod completeness;
#[path = "tests/expression_cfg.rs"]
mod expression_cfg;
#[path = "tests/files.rs"]
mod files;
#[path = "tests/sdk_authentication.rs"]
mod sdk_authentication;
#[path = "tests/sdk_generation.rs"]
mod sdk_generation;
#[path = "test_support.rs"]
mod test_support;
