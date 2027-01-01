/* WHY: 固定版の履歴遷移を移植して互換性を保つため、出典の許諾表記を配布物へ残す。
 * egui 0.36.2: THIRD_PARTY_NOTICES.md を参照。
 */
use std::collections::VecDeque;

use thiserror::Error;

const POINT_CAPACITY: usize = 100;
const STABLE_SECONDS: f32 = 1.0;
const AUTO_CHECKPOINT_SECONDS: f32 = 30.0;

/// timelineへ渡す時刻の検証エラーです。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum HistoryTimeError {
    /// 時刻が有限値でないか、負の値です。
    #[error("history time must be finite and nonnegative")]
    InvalidTime,
    /// 直前に受理した時刻より小さい値です。
    #[error("history time must not move backwards")]
    TimeWentBackwards,
}

#[derive(Clone)]
struct Flux<S> {
    start_time: f64,
    latest_change_time: f64,
    latest_state: S,
}

/// UIや時計に依存しない、値の時系列Undo/Redo履歴です。
///
/// ```
/// use katana_language_editor::editing::EditingTimeline;
///
/// let mut history = EditingTimeline::<String>::new();
/// history.feed_state(0.0, &"a".to_owned())?;
/// history.feed_state(0.1, &"b".to_owned())?;
/// assert_eq!(history.undo(&"b".to_owned()), Some("a".to_owned()));
/// # Ok::<(), katana_language_editor::editing::HistoryTimeError>(())
/// ```
#[derive(Clone)]
pub struct EditingTimeline<S> {
    points: VecDeque<S>,
    redos: Vec<S>,
    flux: Option<Flux<S>>,
    last_time: Option<f64>,
}

impl<S> Default for EditingTimeline<S> {
    fn default() -> Self {
        Self {
            points: VecDeque::new(),
            redos: Vec::new(),
            flux: None,
            last_time: None,
        }
    }
}

impl<S> core::fmt::Debug for EditingTimeline<S> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("EditingTimeline")
            .field("point_count", &self.points.len())
            .field("redo_count", &self.redos.len())
            .field("is_in_flux", &self.flux.is_some())
            .finish()
    }
}

impl<S: Clone + PartialEq> EditingTimeline<S> {
    /// 固定設定の空timelineを作成します。
    pub fn new() -> Self {
        Self::default()
    }

    /// 状態と時刻を記録し、安定時間または自動checkpoint間隔を評価します。
    pub fn feed_state(&mut self, time: f64, state: &S) -> Result<(), HistoryTimeError> {
        self.validate_time(time)?;
        self.last_time = Some(time);
        match self.points.back() {
            None => self.checkpoint(state),
            Some(latest) if latest == state => self.flux = None,
            Some(_) => self.feed_changed_state(time, state),
        }
        Ok(())
    }

    /// 重複を抑止して明示checkpointを追加します。Redo履歴は保持します。
    pub fn checkpoint(&mut self, state: &S) {
        if self.points.back() != Some(state) {
            self.points.push_back(state.clone());
        }
        while self.points.len() > POINT_CAPACITY {
            self.points.pop_front();
        }
        self.flux = None;
    }

    /// Redo履歴を明示的に破棄します。checkpointは変更しません。
    pub fn clear_redo(&mut self) {
        self.redos.clear();
    }

    /// 現在状態を基準に一段Undoし、復元する状態を返します。
    pub fn undo(&mut self, current: &S) -> Option<S> {
        if !self.has_undo(current) {
            return None;
        }
        self.flux = None;
        if let Some(point) = self.points.pop_back_if(|point| &*point == current) {
            self.redos.push(point);
        } else {
            self.redos.push(current.clone());
        }
        self.points.back().cloned()
    }

    /// 現在状態を基準に一段Redoし、復元する状態を返します。
    pub fn redo(&mut self, current: &S) -> Option<S> {
        if !self.points.is_empty() && self.points.back() != Some(current) {
            self.redos.clear();
            return None;
        }
        let state = self.redos.pop()?;
        self.points.push_back(state.clone());
        Some(state)
    }

    /// 現在状態からUndo可能かを返します。
    pub fn has_undo(&self, current: &S) -> bool {
        match self.points.len() {
            0 => false,
            1 => self.points.back() != Some(current),
            _ => true,
        }
    }

    /// 現在状態からRedo可能かを返します。
    pub fn has_redo(&self, current: &S) -> bool {
        !self.redos.is_empty() && self.points.back() == Some(current)
    }

    /// 状態変化のまとまりを蓄積中かを返します。
    pub fn is_in_flux(&self) -> bool {
        self.flux.is_some()
    }

    fn validate_time(&self, time: f64) -> Result<(), HistoryTimeError> {
        if !time.is_finite() || time < 0.0 {
            return Err(HistoryTimeError::InvalidTime);
        }
        if self.last_time.is_some_and(|last| time < last) {
            return Err(HistoryTimeError::TimeWentBackwards);
        }
        Ok(())
    }

    fn feed_changed_state(&mut self, time: f64, state: &S) {
        self.redos.clear();
        match self.flux.as_mut() {
            None => {
                self.flux = Some(Flux {
                    start_time: time,
                    latest_change_time: time,
                    latest_state: state.clone(),
                });
            }
            Some(flux) if flux.latest_state == *state => {
                let stable_for = (time - flux.latest_change_time) as f32;
                if stable_for >= STABLE_SECONDS {
                    self.checkpoint(state);
                }
            }
            Some(flux) => {
                let changing_for = (time - flux.start_time) as f32;
                if changing_for >= AUTO_CHECKPOINT_SECONDS {
                    self.checkpoint(state);
                } else {
                    flux.latest_change_time = time;
                    flux.latest_state = state.clone();
                }
            }
        }
    }
}

mod counts;
mod mapping;
mod scheduling;

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "timeline/count_tests.rs"]
mod count_tests;
