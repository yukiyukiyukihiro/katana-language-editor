use super::{ByteSelection, EditingError};

impl ByteSelection {
    /// 全文置換の前後で各端点のUnicode scalar位置を保持する。
    ///
    /// 論理byte選択の計算だけを行い、本文やeditor状態は更新しない。
    /// KUCから欠落した選択入力を補完するためには使用しない。
    ///
    /// ```
    /// use katana_language_editor::editing::ByteSelection;
    /// let selection = ByteSelection::new(3, 4);
    /// assert_eq!(selection.preserve_character_indices("日A", "A日")?, ByteSelection::new(1, 4));
    /// # Ok::<(), katana_language_editor::editing::EditingError>(())
    /// ```
    pub fn preserve_character_indices(
        self,
        before: &str,
        after: &str,
    ) -> Result<Self, EditingError> {
        self.validate(before)?;
        Ok(Self::new(
            remap_endpoint(self.anchor, before, after),
            remap_endpoint(self.focus, before, after),
        ))
    }
}

fn remap_endpoint(offset: usize, before: &str, after: &str) -> usize {
    let character_index = before[..offset].chars().count();
    after
        .char_indices()
        .nth(character_index)
        .map_or(after.len(), |(byte_offset, _)| byte_offset)
}

#[cfg(test)]
mod tests;
