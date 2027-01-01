use super::*;
use crate::physical_ax_click::{AxBounds, validate_bounds};
use crate::physical_bootstrap_types::AxClickError;
use std::process::Command;

#[test]
fn non_macos_ax_preflight_is_typed_failure() {
    #[cfg(not(target_os = "macos"))]
    assert_eq!(
        AxPreflight::check(),
        Err(AxPreflightError::UnsupportedPlatform)
    );
}

#[test]
fn non_macos_ax_application_element_is_typed_failure() {
    #[cfg(not(target_os = "macos"))]
    assert_eq!(
        platform::from_pid(1),
        Err(AxApplicationElementError::UnsupportedPlatform)
    );
}

#[test]
fn ax_application_element_errors_do_not_include_process_or_raw_data() {
    let errors = [
        AxApplicationElementError::UnsupportedPlatform,
        AxApplicationElementError::AccessibilityNotTrusted,
        AxApplicationElementError::InputAuthorizationNotTrusted,
        AxApplicationElementError::NullElement,
        AxApplicationElementError::Unreachable,
        AxApplicationElementError::SystemFailure,
    ];
    let rendered = format!("{:?}", errors[4]);
    assert_eq!(rendered, "Unreachable");
    assert!(!rendered.contains("pid"));
    assert!(!rendered.contains("0x"));
}

#[test]
fn child_ax_binding_is_private_and_does_not_require_real_preflight() {
    let process = Command::new("true").spawn().expect("test process");
    let child = KatanAChild { child: process };
    let _ = child.ax_application_element();
    #[cfg(not(target_os = "macos"))]
    let _ = AxApplicationElement {};
}

#[test]
fn invalid_bounds_fail_closed_without_exposing_values() {
    for bounds in [
        AxBounds {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 10.0,
        },
        AxBounds {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: f64::NAN,
        },
        AxBounds {
            x: f64::INFINITY,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        },
    ] {
        assert_eq!(
            validate_bounds(bounds),
            Err(AxClickError::BoundsValueInvalid)
        );
    }
    let rendered = format!("{:?}", AxClickError::BoundsValueInvalid);
    assert!(!rendered.contains("10"));
    assert!(!rendered.contains("0x"));
}
