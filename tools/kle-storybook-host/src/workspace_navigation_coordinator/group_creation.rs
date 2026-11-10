use super::{GroupDocumentOpenContext, WorkspaceNavigationCoordinator};
use chrono::Utc;
use std::path::PathBuf;

#[path = "group_creation/types.rs"]
mod types;
pub use types::{GroupDocumentCreateReport, InlineRenameDelivery};

impl WorkspaceNavigationCoordinator {
    pub fn create_group_and_open(
        &mut self,
        name: String,
        color_hex: String,
        members: Vec<PathBuf>,
        context: GroupDocumentOpenContext<'_>,
    ) -> GroupDocumentCreateReport {
        let timestamp = Utc::now().timestamp_micros();
        self.create_group_at_timestamp(timestamp, name, color_hex, members, context)
    }

    fn create_group_at_timestamp(
        &mut self,
        timestamp: i64,
        name: String,
        color_hex: String,
        members: Vec<PathBuf>,
        context: GroupDocumentOpenContext<'_>,
    ) -> GroupDocumentCreateReport {
        let prepared = context.groups.prepare_create(
            group_id(timestamp),
            name,
            color_hex,
            members,
            &mut self.registry,
        );
        /* WHY: このcoordinatorはUI配送を持たず、hostによるrename開始の接続前なので未配送を保持する。 */
        let inline_rename = InlineRenameDelivery::Undelivered {
            group_id: prepared.group_id.clone(),
        };
        let dispatch = self.save_and_open_prepared_group(prepared.to_open, context);
        GroupDocumentCreateReport {
            group_id: prepared.group_id,
            inline_rename,
            dispatch,
        }
    }
}

fn group_id(timestamp: i64) -> String {
    format!("group_{timestamp}")
}

#[cfg(test)]
#[path = "group_creation/tests.rs"]
mod tests;
