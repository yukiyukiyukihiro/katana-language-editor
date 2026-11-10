use super::{EditingTimeline, HistoryTimeError, STABLE_SECONDS};

impl<S> EditingTimeline<S> {
    /// 変化中の値を安定状態として再観測できる、保守的な絶対時刻を返します。
    ///
    /// 時計や履歴を変更しません。flux無しはNone、有限の再観測時刻を
    /// 表現できない場合はInvalidTimeです。実際のcheckpointにはfeed_stateが必要です。
    pub fn next_stable_observation_time(&self) -> Result<Option<f64>, HistoryTimeError> {
        let Some(flux) = &self.flux else {
            return Ok(None);
        };
        let latest = flux.latest_change_time;
        let mut next = latest + f64::from(STABLE_SECONDS);
        /* WHY: 大きな絶対時刻では加算の丸めにより安定時間が経過しない場合がある。 */
        if ((next - latest) as f32) < STABLE_SECONDS {
            next = next.next_up();
        }
        if !next.is_finite() {
            return Err(HistoryTimeError::InvalidTime);
        }
        Ok(Some(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changing(time: f64) -> Result<EditingTimeline<&'static str>, HistoryTimeError> {
        let mut timeline = EditingTimeline::new();
        timeline.feed_state(time, &"seed")?;
        timeline.feed_state(time, &"changed")?;
        Ok(timeline)
    }

    #[test]
    fn no_flux_has_no_wakeup() -> Result<(), HistoryTimeError> {
        let mut timeline = EditingTimeline::new();
        assert_eq!(timeline.next_stable_observation_time()?, None);
        timeline.feed_state(0.0, &"seed")?;
        assert_eq!(timeline.next_stable_observation_time()?, None);
        Ok(())
    }

    #[test]
    fn wakeup_reaches_existing_stable_checkpoint_without_mutation() -> Result<(), HistoryTimeError>
    {
        let mut timeline = changing(0.0)?;
        let time = timeline
            .next_stable_observation_time()?
            .ok_or(HistoryTimeError::InvalidTime)?;
        assert_eq!(time, f64::from(STABLE_SECONDS));
        assert!(timeline.is_in_flux());
        assert_eq!(timeline.next_stable_observation_time()?, Some(time));
        timeline.feed_state(time, &"changed")?;
        assert!(!timeline.is_in_flux());
        assert_eq!(timeline.next_stable_observation_time()?, None);
        assert_eq!(timeline.undo(&"changed"), Some("seed"));
        Ok(())
    }

    #[test]
    fn changing_input_moves_stability_deadline() -> Result<(), HistoryTimeError> {
        const CHANGE_TIME: f64 = 0.5;
        let mut timeline = changing(0.0)?;
        timeline.feed_state(CHANGE_TIME, &"newer")?;
        assert_eq!(
            timeline.next_stable_observation_time()?,
            Some(CHANGE_TIME + f64::from(STABLE_SECONDS))
        );
        Ok(())
    }

    #[test]
    fn wakeup_does_not_consume_undo_redo_or_clock() -> Result<(), HistoryTimeError> {
        let mut timeline = changing(0.0)?;
        timeline.next_stable_observation_time()?;
        timeline.feed_state(0.0, &"changed")?;
        assert_eq!(timeline.undo(&"changed"), Some("seed"));
        assert_eq!(timeline.next_stable_observation_time()?, None);
        assert_eq!(timeline.redo(&"seed"), Some("changed"));
        assert_eq!(timeline.next_stable_observation_time()?, None);
        Ok(())
    }

    #[test]
    fn large_clock_uses_a_representable_stable_time() -> Result<(), HistoryTimeError> {
        const LARGE_TIME: f64 = 1.0e20;
        let mut timeline = changing(LARGE_TIME)?;
        let time = timeline
            .next_stable_observation_time()?
            .ok_or(HistoryTimeError::InvalidTime)?;
        assert!(time > LARGE_TIME);
        timeline.feed_state(time, &"changed")?;
        assert!(!timeline.is_in_flux());
        Ok(())
    }

    #[test]
    fn exhausted_finite_clock_is_an_error_without_mutating_flux() -> Result<(), HistoryTimeError> {
        let timeline = changing(f64::MAX)?;
        let before = timeline.clone();
        assert_eq!(
            timeline.next_stable_observation_time(),
            Err(HistoryTimeError::InvalidTime)
        );
        assert!(timeline.is_in_flux());
        assert_same_state(&timeline, &before);
        Ok(())
    }

    #[test]
    fn represented_wakeup_satisfies_the_existing_float_boundary() -> Result<(), HistoryTimeError> {
        const ROUNDING_TIME: f64 = 0.1;
        for start in [0.0, ROUNDING_TIME, f64::MAX.next_down()] {
            let mut timeline = changing(start)?;
            let before = timeline.clone();
            let next = timeline
                .next_stable_observation_time()?
                .ok_or(HistoryTimeError::InvalidTime)?;
            assert_same_state(&timeline, &before);
            assert!(next.is_finite() && next > start);
            assert!(((next - start) as f32) >= STABLE_SECONDS);
            timeline.feed_state(next, &"changed")?;
            assert!(!timeline.is_in_flux());
        }
        Ok(())
    }

    #[test]
    fn changed_value_at_wakeup_keeps_the_existing_flux_policy() -> Result<(), HistoryTimeError> {
        let mut timeline = changing(0.0)?;
        let next = timeline
            .next_stable_observation_time()?
            .ok_or(HistoryTimeError::InvalidTime)?;
        timeline.feed_state(next, &"newer")?;
        assert!(timeline.is_in_flux());
        assert_eq!(timeline.undo_len(&"newer"), 1);
        assert_eq!(
            timeline.next_stable_observation_time()?,
            Some(next + f64::from(STABLE_SECONDS))
        );
        Ok(())
    }

    fn assert_same_state(left: &EditingTimeline<&str>, right: &EditingTimeline<&str>) {
        assert_eq!(left.points, right.points);
        assert_eq!(left.redos, right.redos);
        assert_eq!(left.last_time, right.last_time);
        assert_eq!(
            left.flux.as_ref().map(|flux| (
                flux.start_time,
                flux.latest_change_time,
                flux.latest_state
            )),
            right.flux.as_ref().map(|flux| (
                flux.start_time,
                flux.latest_change_time,
                flux.latest_state
            ))
        );
    }
}
