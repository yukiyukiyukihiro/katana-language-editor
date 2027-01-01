use super::{bound_dispatcher, bound_root, bound_trace};

const TRACE: &str =
    include_str!("../../../../../../tools/kle-storybook/src/root_dispatch_evidence/callbacks.rs");
const ROOT: &str =
    include_str!("../../../../../../tools/kle-storybook/src/root_dispatch_evidence.rs");
const DISPATCHER: &str =
    include_str!("../../../../../../tools/kle-storybook/src/root_dispatch_evidence/dispatcher.rs");

#[test]
fn requires_real_forwarder_field_and_real_vec_storage() -> syn::Result<()> {
    assert!(bound_root(&syn::parse_file(ROOT)?));
    assert!(bound_trace(&syn::parse_file(TRACE)?));
    assert!(bound_dispatcher(&syn::parse_file(DISPATCHER)?));
    Ok(())
}

#[test]
fn rejects_replaced_root_fields() -> syn::Result<()> {
    for source in [
        ROOT.replace("::callbacks::CallbackTrace", "::callbacks::OtherTrace"),
        ROOT.replace("callbacks:", "other:"),
        ROOT.replace(
            "::std::vec::Vec<katana_ui_core::egui::text_command_surface::KucGlobalActionEvent>",
            "::std::vec::Vec<OtherEvent>",
        ),
        ROOT.replace("root_dispatch_evidence/callbacks.rs", "other.rs"),
        ROOT.replace("root_dispatch_evidence/dispatcher.rs", "other.rs"),
    ] {
        assert!(!bound_root(&syn::parse_file(&source)?));
    }
    Ok(())
}

#[test]
fn rejects_substituted_dispatcher_import() -> syn::Result<()> {
    for source in [
        DISPATCHER.replace("use super::", "use other::"),
        DISPATCHER.replace(
            "use super::StorybookGenericRootForwarder;",
            "use other::Fake as StorybookGenericRootForwarder;",
        ),
    ] {
        assert!(!bound_dispatcher(&syn::parse_file(&source)?));
    }
    Ok(())
}

#[test]
fn rejects_replaced_vec_and_storage_code() -> syn::Result<()> {
    for (from, to) in [
        ("::std::vec::Vec", "OtherVec"),
        (
            "self.records.push((class, count));",
            "self.records.push((class, count + 1));",
        ),
        (
            "self.records.push((class, count));",
            "self.other.push((class, count));",
        ),
        (
            "self.records.push((class, count));",
            "#[cfg(any())] self.records.push((class, count));",
        ),
        (
            "self.records.push((class, count));",
            "self.records.push((class, count)); ui.label(\"bad\");",
        ),
    ] {
        assert!(!bound_trace(&syn::parse_file(&TRACE.replace(from, to))?));
    }
    Ok(())
}
