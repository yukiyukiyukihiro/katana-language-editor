use crate::editing::{DocumentSnapshot, EditTransaction, EditingError};

impl super::MarkdownEditor {
    /// 解決済みの参照文字列を、そのままMarkdown画像構文として挿入します。
    ///
    /// native pathの変換はhostの責務です。成功はtransactionの構築だけを意味し、
    /// 画像取得・保存・選択UIの成功を示しません。
    pub fn insert_image(
        snapshot: &DocumentSnapshot,
        reference: &str,
    ) -> Result<EditTransaction, EditingError> {
        if snapshot.is_read_only() {
            return Err(EditingError::ReadOnly);
        }
        let image = format!("![]({reference})");
        EditTransaction::replace_selection(snapshot, image)
    }
}

#[cfg(test)]
#[path = "image_tests.rs"]
mod tests;
