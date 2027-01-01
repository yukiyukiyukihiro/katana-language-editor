use super::stimulus::PoisonStimulus;
use super::{Error, FailureResultExt, Slot, StorybookRootError, TestResult};
use super::{WindowExitError, WindowLifecycleFailure};
use crate::host_types_runtime::host_workspace::diagnostics::AppTerminalFailure;
use crate::window::exit::{NativeHostCreationError, finish_native, has_failure, record_first};
use std::sync::{Arc, Weak};

pub(super) struct PoisonedExit {
    pub(super) error: WindowExitError,
    pub(super) native_source: *const dyn Error,
    expected: Weak<AppTerminalFailure>,
}

impl PoisonedExit {
    pub(super) fn collect(first: StorybookRootError) -> TestResult<Self> {
        let expected = Arc::downgrade(&first.0);
        let slot = Slot::new(None);
        record_first(&slot, WindowLifecycleFailure::Host(first.clone()));
        PoisonStimulus::apply(&slot)?;
        Self::assert_lock_error(&slot, &first)?;
        Self::reject_replacement(&slot, &first)?;
        let (native, native_source) = Self::native(&first)?;
        let error = finish_native(&slot, Err(native)).require_failure("poison aggregate")?;
        drop(slot);
        drop(first);
        Ok(Self {
            error,
            native_source,
            expected,
        })
    }

    pub(super) fn expected_host(&self) -> TestResult<StorybookRootError> {
        Ok(StorybookRootError(
            self.expected.upgrade().ok_or("first fatal dropped")?,
        ))
    }

    fn assert_lock_error(slot: &Slot, first: &StorybookRootError) -> TestResult {
        let poisoned = slot
            .lock()
            .require_failure("real slot lock must return Err")?;
        let guard = poisoned.into_inner();
        let Some(WindowLifecycleFailure::Host(retained)) = guard.as_ref() else {
            return Err("poison lost first host".into());
        };
        assert!(Arc::ptr_eq(&retained.0, &first.0));
        Ok(())
    }

    fn reject_replacement(slot: &Slot, first: &StorybookRootError) -> TestResult {
        assert!(has_failure(slot));
        let mut fence = crate::app_update_fence::AppUpdateFence::new();
        const LAST: u64 = 1;
        const EARLIER: u64 = 0;
        assert_eq!(fence.claim(LAST), Ok(true));
        let raw = fence.claim(EARLIER).require_failure("frame regression")?;
        record_first(
            slot,
            WindowLifecycleFailure::Frame(crate::root_runtime::RawDebugError::new(raw)),
        );
        assert!(slot.is_poisoned());
        Self::assert_lock_error(slot, first)
    }

    fn native(first: &StorybookRootError) -> TestResult<(eframe::Error, *const dyn Error)> {
        let concrete = Box::new(NativeHostCreationError(first.clone()));
        let NativeHostCreationError(original) = concrete.as_ref();
        assert!(Arc::ptr_eq(&original.0, &first.0));
        let source = std::ptr::from_ref(concrete.source().ok_or("native creator source")?);
        let erased: Box<dyn Error + Send + Sync> = concrete;
        Ok((eframe::Error::AppCreation(erased), source))
    }
}
