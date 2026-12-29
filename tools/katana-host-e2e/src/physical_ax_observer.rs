#[cfg(target_os = "macos")]
use crate::{
    AxObserverError,
    physical_bootstrap_types::{AxApplicationElement, KatanAChild},
};
#[cfg(target_os = "macos")]
#[path = "physical_ax_observer/notification.rs"]
mod notification;
#[cfg(target_os = "macos")]
#[path = "physical_ax_observer/registration.rs"]
mod registration;
#[cfg(target_os = "macos")]
use notification::{AxWindowExpectation, CallbackState, window_created_callback};
#[cfg(target_os = "macos")]
use registration::{attach_to_current_run_loop, create_ax_observer, register_ax_notification};

const NOTIFICATION_WAIT_SECONDS: f64 = 30.0;

#[cfg(target_os = "macos")]
pub struct AxWindowCreatedObserver {
    observer: objc2_core_foundation::CFRetained<objc2_application_services::AXObserver>,
    run_loop: objc2_core_foundation::CFRetained<objc2_core_foundation::CFRunLoop>,
    source: objc2_core_foundation::CFRetained<objc2_core_foundation::CFRunLoopSource>,
    observed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    callback_state: std::ptr::NonNull<CallbackState>,
}
#[cfg(target_os = "macos")]
impl AxWindowCreatedObserver {
    pub fn register(
        application: &AxApplicationElement,
        child: &KatanAChild,
    ) -> Result<Self, AxObserverError> {
        Self::register_with_expectation(application, child, AxWindowExpectation::AnyWindow)
    }

    pub fn register_native_dialog(
        application: &AxApplicationElement,
        child: &KatanAChild,
    ) -> Result<Self, AxObserverError> {
        Self::register_with_expectation(application, child, AxWindowExpectation::NativeDialog)
    }

    fn register_with_expectation(
        application: &AxApplicationElement,
        child: &KatanAChild,
        expectation: AxWindowExpectation,
    ) -> Result<Self, AxObserverError> {
        let observed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let callback_state = Box::into_raw(Box::new(CallbackState {
            observed: observed.clone(),
            expectation,
        }));
        let observer = create_ax_observer(child.process_id() as i32, callback_state)?;
        register_ax_notification(&observer, application, callback_state)?;
        let (run_loop, source) = attach_to_current_run_loop(&observer, callback_state)?;
        Ok(Self {
            observer,
            run_loop,
            source,
            observed,
            callback_state: unsafe { std::ptr::NonNull::new_unchecked(callback_state) },
        })
    }

    pub fn wait_for_notification(self) -> Result<(), AxObserverError> {
        let deadline = std::time::Instant::now()
            + std::time::Duration::from_secs_f64(NOTIFICATION_WAIT_SECONDS);
        while !self.observed.load(std::sync::atomic::Ordering::Acquire) {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            let _ = objc2_core_foundation::CFRunLoop::run_in_mode(
                unsafe { objc2_core_foundation::kCFRunLoopDefaultMode },
                remaining.as_secs_f64(),
                true,
            );
        }
        let observed = self.observed.load(std::sync::atomic::Ordering::Acquire);
        let _ = &self.observer;
        if observed {
            Ok(())
        } else {
            Err(AxObserverError::NotificationNotObserved)
        }
    }

    pub fn wait_for_existing_window_or_notification(
        self,
        application: &AxApplicationElement,
    ) -> Result<(), AxObserverError> {
        if application
            .has_existing_window()
            .map_err(|_| AxObserverError::ExistingWindowQueryFailed)?
        {
            return Ok(());
        }
        self.wait_for_notification()
    }
}

#[cfg(target_os = "macos")]
impl Drop for AxWindowCreatedObserver {
    fn drop(&mut self) {
        self.run_loop.remove_source(Some(&self.source), unsafe {
            objc2_core_foundation::kCFRunLoopDefaultMode
        });
        unsafe { drop(Box::from_raw(self.callback_state.as_ptr())) };
    }
}
