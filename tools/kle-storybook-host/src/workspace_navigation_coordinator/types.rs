#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceUnsupportedKind {
    Image,
    BinaryDocument,
    VirtualPath,
}
