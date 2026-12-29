use super::{AX_FOCUSED, AX_POSITION, AX_SIZE};
use crate::physical_ax_click::AxBounds;
use crate::physical_bootstrap_types::AxClickError;
use objc2_application_services::{AXError, AXUIElement, AXValue, AXValueType};
use objc2_core_foundation::{CFBoolean, CFRetained, CFString, CFType, CGPoint, CGSize};
use std::ffi::c_void;
use std::ptr::{NonNull, null};

pub(super) fn read_focused(element: &CFRetained<AXUIElement>) -> Result<bool, AxClickError> {
    let attribute = CFString::from_str(AX_FOCUSED);
    let mut raw = null();
    let status = unsafe { element.copy_attribute_value(&attribute, NonNull::from(&mut raw)) };
    if status != AXError::Success {
        return Err(AxClickError::TargetSelection);
    }
    let raw = NonNull::new(raw as *mut CFType).ok_or(AxClickError::TargetSelection)?;
    let value: CFRetained<CFType> = unsafe { CFRetained::from_raw(raw) };
    let value: CFRetained<CFBoolean> = value
        .downcast()
        .map_err(|_| AxClickError::TargetSelection)?;
    Ok(value.value())
}

pub(super) fn read_bounds(element: &CFRetained<AXUIElement>) -> Result<AxBounds, AxClickError> {
    let position = read_value(element, AX_POSITION, AXValueType::CGPoint)?;
    let size = read_value(element, AX_SIZE, AXValueType::CGSize)?;
    let position = decode_point(&position)?;
    let size = decode_size(&size)?;
    Ok(AxBounds {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    })
}

fn read_value(
    element: &CFRetained<AXUIElement>,
    attribute: &str,
    expected_type: AXValueType,
) -> Result<CFRetained<AXValue>, AxClickError> {
    let attribute = CFString::from_str(attribute);
    let mut raw = null();
    let status = unsafe { element.copy_attribute_value(&attribute, NonNull::from(&mut raw)) };
    if status != AXError::Success {
        return Err(if status == AXError::AttributeUnsupported {
            AxClickError::BoundsMissing
        } else {
            AxClickError::SystemFailure
        });
    }
    let raw = NonNull::new(raw as *mut CFType).ok_or(AxClickError::BoundsMissing)?;
    let value: CFRetained<CFType> = unsafe { CFRetained::from_raw(raw) };
    let value: CFRetained<AXValue> = value
        .downcast()
        .map_err(|_| AxClickError::BoundsTypeMismatch)?;
    if unsafe { value.r#type() } != expected_type {
        return Err(AxClickError::BoundsTypeMismatch);
    }
    Ok(value)
}

fn decode_point(value: &AXValue) -> Result<CGPoint, AxClickError> {
    let mut point = CGPoint::default();
    let pointer = NonNull::from(&mut point).cast::<c_void>();
    if unsafe { value.value(AXValueType::CGPoint, pointer) } {
        Ok(point)
    } else {
        Err(AxClickError::BoundsTypeMismatch)
    }
}

fn decode_size(value: &AXValue) -> Result<CGSize, AxClickError> {
    let mut size = CGSize::default();
    let pointer = NonNull::from(&mut size).cast::<c_void>();
    if unsafe { value.value(AXValueType::CGSize, pointer) } {
        Ok(size)
    } else {
        Err(AxClickError::BoundsTypeMismatch)
    }
}
