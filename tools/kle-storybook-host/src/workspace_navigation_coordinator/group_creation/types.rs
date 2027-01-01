use crate::GroupDocumentAddReport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineRenameDelivery {
    Undelivered { group_id: String },
}

#[derive(Debug)]
pub struct GroupDocumentCreateReport {
    pub group_id: String,
    pub inline_rename: InlineRenameDelivery,
    pub dispatch: GroupDocumentAddReport,
}
