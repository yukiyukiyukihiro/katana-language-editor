#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AppUpdateFence {
    last: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FrameRegression {
    pub(crate) last: u64,
    pub(crate) attempted: u64,
}

impl AppUpdateFence {
    pub(crate) const fn new() -> Self {
        Self { last: None }
    }

    pub(crate) fn claim(&mut self, frame: u64) -> Result<bool, FrameRegression> {
        if let Some(last) = self.last {
            if frame < last {
                return Err(FrameRegression {
                    last,
                    attempted: frame,
                });
            }
            if frame == last {
                return Ok(false);
            }
        }

        self.last = Some(frame);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::{AppUpdateFence, FrameRegression};

    const FIRST_FRAME: u64 = 0;
    const NEXT_FRAME: u64 = 1;
    const LARGE_FRAME: u64 = u64::MAX - NEXT_FRAME;
    const MAX_FRAME: u64 = u64::MAX;
    const LAST_CLAIMED_FRAME: u64 = 9;
    const REGRESSED_FRAME: u64 = 8;
    const RECOVERED_FRAME: u64 = 10;
    const POLL_FAILURE_FRAME: u64 = 42;

    #[test]
    fn claims_first_frame_zero_once() {
        let mut fence = AppUpdateFence::new();

        assert_eq!(fence.claim(FIRST_FRAME), Ok(true));
        assert_eq!(fence.claim(FIRST_FRAME), Ok(false));
    }

    #[test]
    fn claims_increasing_frames_and_large_jumps() {
        let mut fence = AppUpdateFence::new();

        assert_eq!(fence.claim(FIRST_FRAME), Ok(true));
        assert_eq!(fence.claim(NEXT_FRAME), Ok(true));
        assert_eq!(fence.claim(LARGE_FRAME), Ok(true));
        assert_eq!(fence.claim(MAX_FRAME), Ok(true));
    }

    #[test]
    fn regression_does_not_change_last_claim() {
        let mut fence = AppUpdateFence::new();
        assert_eq!(fence.claim(LAST_CLAIMED_FRAME), Ok(true));

        assert_eq!(
            fence.claim(REGRESSED_FRAME),
            Err(FrameRegression {
                last: LAST_CLAIMED_FRAME,
                attempted: REGRESSED_FRAME,
            })
        );
        assert_eq!(fence.claim(LAST_CLAIMED_FRAME), Ok(false));
        assert_eq!(fence.claim(RECOVERED_FRAME), Ok(true));
    }

    #[test]
    fn claim_before_poll_prevents_same_frame_retry_after_failure() {
        let mut fence = AppUpdateFence::new();

        assert_eq!(fence.claim(POLL_FAILURE_FRAME), Ok(true));
        /* WHY: poll失敗後も同frameで再びpopさせないため、claimの確定はpoll結果に依存させない。 */
        assert_eq!(fence.claim(POLL_FAILURE_FRAME), Ok(false));
    }
}
