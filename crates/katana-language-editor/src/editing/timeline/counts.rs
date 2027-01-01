use super::EditingTimeline;

impl<S: Clone + PartialEq> EditingTimeline<S> {
    /// 現在状態を基準にしたUndo可能な回数を返します。
    ///
    /// 履歴の状態遷移や同一性ではなく、渡された値との一致から算出します。
    /// 履歴は変更しません。
    pub fn undo_len(&self, current: &S) -> usize {
        self.points.len() - usize::from(self.points.back() == Some(current))
    }

    /// 現在状態を基準にしたRedo可能な回数を返します。
    ///
    /// 履歴の状態遷移や同一性ではなく、渡された値との一致から算出します。
    /// 履歴は変更しません。
    pub fn redo_len(&self, current: &S) -> usize {
        if self.has_redo(current) {
            self.redos.len()
        } else {
            0
        }
    }
}
