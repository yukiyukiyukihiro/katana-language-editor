pub(super) struct CallbackState {
    pub(super) observed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub(super) expectation: AxWindowExpectation,
}

#[derive(Clone, Copy)]
pub(super) enum AxWindowExpectation {
    AnyWindow,
    NativeDialog,
}

pub(super) unsafe extern "C-unwind" fn window_created_callback(
    _observer: std::ptr::NonNull<objc2_application_services::AXObserver>,
    element: std::ptr::NonNull<objc2_application_services::AXUIElement>,
    _notification: std::ptr::NonNull<objc2_core_foundation::CFString>,
    refcon: *mut std::ffi::c_void,
) {
    let state = unsafe { &*(refcon.cast::<CallbackState>()) };
    if !notification_matches_expectation(element, state.expectation) {
        return;
    }
    state
        .observed
        .store(true, std::sync::atomic::Ordering::Release);
    if let Some(run_loop) = objc2_core_foundation::CFRunLoop::current() {
        run_loop.stop();
    }
}

fn notification_matches_expectation(
    element: std::ptr::NonNull<objc2_application_services::AXUIElement>,
    expectation: AxWindowExpectation,
) -> bool {
    match expectation {
        AxWindowExpectation::AnyWindow => true,
        AxWindowExpectation::NativeDialog => crate::physical_ax_dialog::is_native_dialog(element),
    }
}
