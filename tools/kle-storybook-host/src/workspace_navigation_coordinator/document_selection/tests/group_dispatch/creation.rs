use super::{
    BFixture, DocumentSelectionOutcome, TestResult, capture, expected, helpers, read, saved, six,
    stages, with_fixture,
};
use crate::{
    GroupDocumentCreateReport, GroupDocumentOpenContext, InlineRenameDelivery, TextAccessPolicy,
};
use serde_json::{Value, json};
use std::path::PathBuf;

#[path = "creation/clock.rs"]
mod clock;
#[path = "creation/failures.rs"]
mod failures;
#[path = "creation/fifo.rs"]
mod fifo;
#[path = "creation/groups.rs"]
mod groups;
#[path = "creation/oracle.rs"]
mod oracle;
#[path = "creation/paths.rs"]
mod paths;
#[path = "creation/state.rs"]
mod state;

impl BFixture {
    fn i5_create(
        &mut self,
        name: &str,
        color: &str,
        paths: Vec<PathBuf>,
        read_only: bool,
    ) -> GroupDocumentCreateReport {
        let Self {
            nav,
            groups,
            store,
            documents,
            workspace,
            error,
            root: _root,
        } = self;
        nav.create_group_and_open(
            name.into(),
            color.into(),
            paths,
            GroupDocumentOpenContext {
                groups,
                store,
                documents,
                workspace,
                settings_save_error: error,
                policy: TextAccessPolicy { read_only },
            },
        )
    }
}

fn undelivered(report: &GroupDocumentCreateReport) {
    assert_eq!(
        report.inline_rename,
        InlineRenameDelivery::Undelivered {
            group_id: report.group_id.clone(),
        }
    );
}

fn initial_groups_plus(id: &str, name: &str, color: &str, members: &[PathBuf]) -> Value {
    let members = members
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    json!([
        {"id":"g","name":"first","color_hex":"#123456","collapsed":true,"members":["A","A","./A"]},
        {"id":"demo","name":"demo","color_hex":"#123456","collapsed":true,"members":["Katana://keep"]},
        {"id":id,"name":name,"color_hex":color,"collapsed":false,"members":members}
    ])
}
