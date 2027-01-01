use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TabDragAdmissionError {
    #[error("drag lease cut does not match")]
    WrongCut,
    #[error("drag checkpoint does not match")]
    CheckpointMismatch,
    #[error("drag has already started")]
    AlreadyStarted,
    #[error("drag has not started")]
    NotStarted,
    #[error("drag admission has completed")]
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabDragTerminal<C> {
    Ready(C),
    Revoked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Issued,
    Started,
    Terminated,
}

/// 一つのleaseに対する開始と終端の認可。
///
/// 呼出し側のcheckpointにはsource occurrenceとrecord UUID、全raw順序・path・pin・
/// group所属などの意味状態、root・navigation・request、および意味変更ごとに進む
/// 世代を含める。値の一致だけではABAを防げない。
#[derive(Debug)]
pub struct TabDragAdmission<C> {
    cut: Uuid,
    checkpoint: C,
    phase: Phase,
}

impl<C: Clone + PartialEq> TabDragAdmission<C> {
    pub fn new(checkpoint: C) -> Self {
        Self {
            cut: Uuid::new_v4(),
            checkpoint,
            phase: Phase::Issued,
        }
    }

    pub const fn cut(&self) -> Uuid {
        self.cut
    }

    pub fn start(&mut self, cut: Uuid, current: &C) -> Result<(), TabDragAdmissionError> {
        self.validate_cut(cut)?;
        match self.phase {
            Phase::Started => return Err(TabDragAdmissionError::AlreadyStarted),
            Phase::Terminated => return Err(TabDragAdmissionError::Completed),
            Phase::Issued => {}
        }
        if &self.checkpoint != current {
            self.phase = Phase::Terminated;
            return Err(TabDragAdmissionError::CheckpointMismatch);
        }
        self.phase = Phase::Started;
        Ok(())
    }

    pub fn finish(
        &mut self,
        cut: Uuid,
        current: Option<&C>,
    ) -> Result<TabDragTerminal<C>, TabDragAdmissionError> {
        self.validate_cut(cut)?;
        match self.phase {
            Phase::Issued => return Err(TabDragAdmissionError::NotStarted),
            Phase::Terminated => return Err(TabDragAdmissionError::Completed),
            Phase::Started => {}
        }
        self.phase = Phase::Terminated;
        if current == Some(&self.checkpoint) {
            Ok(TabDragTerminal::Ready(self.checkpoint.clone()))
        } else {
            Ok(TabDragTerminal::Revoked)
        }
    }

    pub fn cancel(&mut self, cut: Uuid) -> Result<(), TabDragAdmissionError> {
        self.validate_cut(cut)?;
        self.phase = Phase::Terminated;
        Ok(())
    }

    fn validate_cut(&self, cut: Uuid) -> Result<(), TabDragAdmissionError> {
        if self.cut == cut {
            Ok(())
        } else {
            Err(TabDragAdmissionError::WrongCut)
        }
    }
}

#[cfg(test)]
#[path = "tab_drag_admission/tests.rs"]
mod tests;
