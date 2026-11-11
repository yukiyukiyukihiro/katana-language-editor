use super::{Slot, TestResult};
use std::{
    panic::{catch_unwind, resume_unwind},
    sync::atomic::{AtomicBool, Ordering},
};

struct PlannedPoison;

pub(super) struct PoisonStimulus;

impl PoisonStimulus {
    pub(super) fn apply(slot: &Slot) -> TestResult {
        assert!(!slot.is_poisoned());
        let reached = AtomicBool::new(false);
        let marker = Box::new(PlannedPoison);
        /* WHY: poison自体を局所刺激し、Guardをunwind中にdropする。商用失敗やassertは捕捉しない。 */
        let caught = catch_unwind(|| -> Result<(), &'static str> {
            let _guard = slot.lock().map_err(|_| "fresh poison slot lock failed")?;
            reached.store(true, Ordering::SeqCst);
            resume_unwind(marker)
        });
        match caught {
            Err(payload) => drop(payload),
            Ok(result) => {
                result?;
                return Err("planned poison unwind did not occur".into());
            }
        }
        assert!(reached.load(Ordering::SeqCst));
        assert!(slot.is_poisoned());
        Ok(())
    }
}
