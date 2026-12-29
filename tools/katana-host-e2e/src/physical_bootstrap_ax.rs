use crate::ax_target_locator::{AxTargetLocator, AxTargetProof, AxTargetSelectionError};
use crate::physical_bootstrap_types::{
    AxApplicationElement, AxApplicationElementError, AxPreflight, AxPreflightError, KatanAChild,
};
use std::fmt;

impl AxApplicationElement {
    fn from_pid(pid: u32) -> Result<Self, AxApplicationElementError> {
        platform::from_pid(pid)
    }

    pub(crate) fn from_observation_pid(pid: u32) -> Result<Self, AxApplicationElementError> {
        platform::from_pid(pid)
    }

    pub fn locate(
        &self,
        locator: &AxTargetLocator,
    ) -> Result<AxTargetProof, AxTargetSelectionError> {
        platform::locate(self, locator)
    }

    pub fn click(
        &self,
        locator: &AxTargetLocator,
    ) -> Result<(), crate::physical_bootstrap_types::AxClickError> {
        crate::physical_ax_click::AxClicker::click(self, locator)
    }
}

impl fmt::Display for AxPreflightError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnsupportedPlatform => {
                "macOS Accessibility preflight is unsupported on this platform"
            }
            Self::AccessibilityNotTrusted => "macOS Accessibility authorization is not trusted",
            Self::InputAuthorizationNotTrusted => "macOS input-event authorization is not trusted",
        })
    }
}

impl std::error::Error for AxPreflightError {}

impl fmt::Display for AxApplicationElementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnsupportedPlatform => "AX application elements are unsupported on this platform",
            Self::AccessibilityNotTrusted => "macOS Accessibility authorization is not trusted",
            Self::InputAuthorizationNotTrusted => "macOS input-event authorization is not trusted",
            Self::NullElement => "macOS returned no AX application element",
            Self::Unreachable => "KatanA AX application element is not reachable",
            Self::SystemFailure => "macOS failed to create the AX application element",
        })
    }
}

impl std::error::Error for AxApplicationElementError {}

impl fmt::Display for crate::physical_bootstrap_types::AxClickError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnsupportedPlatform => "AX click is unsupported on this platform",
            Self::AccessibilityNotTrusted => "macOS Accessibility authorization is not trusted",
            Self::TargetSelection => "current AX snapshot did not yield one valid target",
            Self::TargetRevalidationFailed => "current AX target identity could not be revalidated",
            Self::BoundsMissing => "current AX target has no position or size",
            Self::BoundsTypeMismatch => "current AX target bounds have an unexpected type",
            Self::BoundsValueInvalid => "current AX target bounds are not finite and positive",
            Self::EventAuthorizationNotTrusted => "macOS input event authorization is not trusted",
            Self::EventSourceCreationFailed => "macOS failed to create an input event source",
            Self::EventCreationFailed => "macOS failed to create a mouse event",
            Self::EventPostFailed => "macOS failed to post a mouse event",
            Self::SystemFailure => "macOS input event system failed",
        })
    }
}

impl std::error::Error for crate::physical_bootstrap_types::AxClickError {}

impl AxPreflight {
    pub fn check() -> Result<(), AxPreflightError> {
        platform::check()
    }
}

impl KatanAChild {
    pub fn ax_application_element(
        &self,
    ) -> Result<AxApplicationElement, AxApplicationElementError> {
        AxPreflight::check().map_err(|error| match error {
            AxPreflightError::UnsupportedPlatform => AxApplicationElementError::UnsupportedPlatform,
            AxPreflightError::AccessibilityNotTrusted => {
                AxApplicationElementError::AccessibilityNotTrusted
            }
            AxPreflightError::InputAuthorizationNotTrusted => {
                AxApplicationElementError::InputAuthorizationNotTrusted
            }
        })?;
        AxApplicationElement::from_pid(self.process_id())
    }

    pub fn locate_ax_target(
        &self,
        locator: &AxTargetLocator,
    ) -> Result<AxTargetProof, AxTargetSelectionError> {
        self.ax_application_element()
            .map_err(|_| AxTargetSelectionError::AccessibilityFailure)?
            .locate(locator)
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::{AxApplicationElement, AxApplicationElementError, AxPreflightError};
    use crate::ax_target_locator::{AxTargetLocator, AxTargetProof, AxTargetSelectionError};
    use objc2_application_services::{AXError, AXIsProcessTrusted, AXUIElement};
    use std::ffi::c_int;
    use std::ptr::NonNull;

    unsafe extern "C-unwind" {
        fn AXUIElementCreateApplication(pid: c_int) -> Option<NonNull<AXUIElement>>;
    }

    pub(super) fn check() -> Result<(), AxPreflightError> {
        if unsafe { !AXIsProcessTrusted() } {
            return Err(AxPreflightError::AccessibilityNotTrusted);
        }
        if !objc2_core_graphics::CGPreflightPostEventAccess() {
            return Err(AxPreflightError::InputAuthorizationNotTrusted);
        }
        Ok(())
    }

    pub(super) fn from_pid(pid: u32) -> Result<AxApplicationElement, AxApplicationElementError> {
        let element = unsafe { AXUIElementCreateApplication(pid as c_int) }
            .ok_or(AxApplicationElementError::NullElement)?;
        let element = unsafe { objc2_core_foundation::CFRetained::from_raw(element) };
        let application = AxApplicationElement { element };
        let mut observed_pid = 0 as c_int;
        let status = unsafe { application.element.pid(NonNull::from(&mut observed_pid)) };
        if status != AXError::Success {
            return Err(AxApplicationElementError::Unreachable);
        }
        if observed_pid != pid as c_int {
            return Err(AxApplicationElementError::SystemFailure);
        }
        Ok(application)
    }

    pub(super) fn locate(
        application: &AxApplicationElement,
        locator: &AxTargetLocator,
    ) -> Result<AxTargetProof, AxTargetSelectionError> {
        crate::ax_target_locator::mac::AxTargetTraversal::locate(&application.element, locator)
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::{AxApplicationElement, AxApplicationElementError, AxPreflightError};
    use crate::ax_target_locator::{AxTargetLocator, AxTargetProof, AxTargetSelectionError};

    pub(super) fn check() -> Result<(), AxPreflightError> {
        Err(AxPreflightError::UnsupportedPlatform)
    }
    pub(super) fn from_pid(_pid: u32) -> Result<AxApplicationElement, AxApplicationElementError> {
        Err(AxApplicationElementError::UnsupportedPlatform)
    }
    pub(super) fn locate(
        _application: &AxApplicationElement,
        _locator: &AxTargetLocator,
    ) -> Result<AxTargetProof, AxTargetSelectionError> {
        Err(AxTargetSelectionError::UnsupportedPlatform)
    }
}

#[cfg(test)]
#[path = "physical_bootstrap_ax_tests.rs"]
mod tests;
