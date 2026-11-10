use super::HistoryInputDocument;
use crate::host::{FunctionalEditorHost, HostError};

impl FunctionalEditorHost {
    /// 投影同期後、入力前の観測を開始する。未消費の観測は上書きしない。
    pub fn begin_history_input_document(&self) -> Result<(), HostError> {
        let shared = self.shared();
        let mut state = shared
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        if state.history_input_document.is_some() {
            return Err(HostError::PendingHistoryInput);
        }
        state.history_input_document =
            Some(HistoryInputDocument::presented(state.snapshot.clone()));
        Ok(())
    }

    /// 成功frameの結合又は失敗frameの破棄のため、一回だけ観測値を取り出す。
    pub fn take_history_input_document(&self) -> Result<Option<HistoryInputDocument>, HostError> {
        let shared = self.shared();
        let mut state = shared
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        Ok(state.history_input_document.take())
    }
}
