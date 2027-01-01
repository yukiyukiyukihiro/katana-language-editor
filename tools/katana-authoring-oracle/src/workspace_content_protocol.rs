#[path = "workspace_content_protocol/dto.rs"]
pub mod dto;
#[path = "workspace_content_protocol/error.rs"]
pub mod error;
#[path = "workspace_content_protocol/paths.rs"]
pub mod paths;
#[path = "workspace_content_protocol/stdio.rs"]
pub mod stdio;
#[path = "workspace_content_protocol/validation.rs"]
mod validation;

pub const SCHEMA: &str = "kle.workspace-content-comparison.v1";
pub const MAX_REQUEST_BYTES: usize = 512 * 1024;
pub const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/* WHY: 両バイナリで同じ通信単体テストを使うが、二OSの実行証跡とは見なさない。 */
#[cfg(test)]
#[path = "workspace_content_protocol/tests.rs"]
mod tests;
