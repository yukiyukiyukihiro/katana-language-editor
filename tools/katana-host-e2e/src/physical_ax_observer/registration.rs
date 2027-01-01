use super::{AxApplicationElement, AxObserverError, CallbackState, window_created_callback};

pub(super) fn create_ax_observer(
    process_id: i32,
    callback_state: *mut CallbackState,
) -> Result<
    objc2_core_foundation::CFRetained<objc2_application_services::AXObserver>,
    AxObserverError,
> {
    use objc2_application_services::{AXError, AXObserver};
    use std::ptr::{NonNull, null_mut};

    let mut raw = null_mut();
    let status = unsafe {
        AXObserver::create(
            process_id,
            Some(window_created_callback),
            NonNull::from(&mut raw),
        )
    };
    if status != AXError::Success {
        unsafe { drop(Box::from_raw(callback_state)) };
        return Err(AxObserverError::CreateFailed);
    }
    let Some(raw) = NonNull::new(raw) else {
        unsafe { drop(Box::from_raw(callback_state)) };
        return Err(AxObserverError::CreateFailed);
    };
    Ok(unsafe { objc2_core_foundation::CFRetained::from_raw(raw) })
}

pub(super) fn register_ax_notification(
    observer: &objc2_application_services::AXObserver,
    application: &AxApplicationElement,
    callback_state: *mut CallbackState,
) -> Result<(), AxObserverError> {
    use objc2_application_services::AXError;
    use objc2_core_foundation::CFString;
    use std::ffi::c_void;

    let notification = CFString::from_str("AXWindowCreated");
    let status = unsafe {
        observer.add_notification(
            &application.element,
            &notification,
            callback_state.cast::<c_void>(),
        )
    };
    if status != AXError::Success {
        unsafe { drop(Box::from_raw(callback_state)) };
        return Err(AxObserverError::RegisterFailed);
    }
    Ok(())
}

pub(super) fn attach_to_current_run_loop(
    observer: &objc2_application_services::AXObserver,
    callback_state: *mut CallbackState,
) -> Result<
    (
        objc2_core_foundation::CFRetained<objc2_core_foundation::CFRunLoop>,
        objc2_core_foundation::CFRetained<objc2_core_foundation::CFRunLoopSource>,
    ),
    AxObserverError,
> {
    let Some(run_loop) = objc2_core_foundation::CFRunLoop::current() else {
        unsafe { drop(Box::from_raw(callback_state)) };
        return Err(AxObserverError::RunLoopUnavailable);
    };
    let source = unsafe { observer.run_loop_source() };
    run_loop.add_source(Some(&source), unsafe {
        objc2_core_foundation::kCFRunLoopDefaultMode
    });
    Ok((run_loop, source))
}
