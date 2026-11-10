use super::{EditingTimeline, Flux};

impl<S> EditingTimeline<S> {
    /// 履歴を消費して保持値を変換し、保存順序・Redo・時刻を維持します。
    ///
    /// 変換後に等価となる点も統合しません。同値性を変える場合の履歴操作は
    /// 呼出し側で検証してください。時刻の再feedやcheckpointは行いません。
    pub fn map_states<T>(self, mut map: impl FnMut(S) -> T) -> EditingTimeline<T> {
        EditingTimeline {
            points: self.points.into_iter().map(&mut map).collect(),
            redos: self.redos.into_iter().map(&mut map).collect(),
            flux: self.flux.map(|flux| Flux {
                start_time: flux.start_time,
                latest_change_time: flux.latest_change_time,
                latest_state: map(flux.latest_state),
            }),
            last_time: self.last_time,
        }
    }
}
