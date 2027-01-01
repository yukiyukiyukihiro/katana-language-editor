use super::{CALLBACKS, ROOT, is_observer};

fn source() -> String {
    let methods: String = CALLBACKS.iter().map(|(name, class, event)| format!(
        "fn {name}(&mut self, events: std::vec::Vec<{event}>) -> std::result::Result<(), Self::Error> {{
            {global_retention}
            self.callbacks.record({ROOT}::EguiTextCommandSurfaceRootEventChildClass::{class}, events.len());
            ::std::result::Result::Ok(())
        }}",
        global_retention = if *class == "GlobalAction" {
            "self.global_action_events.extend(events.iter().cloned());"
        } else {
            ""
        }
    )).collect();
    format!(
        "impl {ROOT}::KucRootEventBatchDispatcher for StorybookGenericRootForwarder {{
        type Error = std::convert::Infallible;
        {methods}
    }}"
    )
}

fn accepts(source: &str) -> syn::Result<bool> {
    let parsed = syn::parse_str::<syn::ItemImpl>(source)?;
    Ok(is_observer(&parsed))
}

#[test]
fn invalid_fixture_syntax_is_an_error_not_an_acceptance_decision() {
    assert!(accepts("impl broken {").is_err());
}

#[test]
fn accepts_exact_complete_count_only_dispatcher() -> syn::Result<()> {
    assert!(accepts(&source())?);
    Ok(())
}

#[test]
fn rejects_payload_access_wrong_counts_and_mapping_in_every_callback() -> syn::Result<()> {
    for (_, class, _) in CALLBACKS {
        let original = source();
        let count = format!("::{class}, events.len()");
        for changed in [
            original.replace(&count, &format!("::{class}, 0")),
            original.replace(&count, &format!("::{class}, events.capacity()")),
            original.replace(
                &count,
                &format!("::{class}, {{ events.clear(); events.len() }}"),
            ),
            original.replace(&count, "::Invalid, events.len()"),
        ] {
            assert!(!accepts(&changed)?, "accepted: {changed}");
        }
    }
    Ok(())
}

#[test]
fn retains_only_typed_global_actions_and_rejects_all_other_stateful_shapes() -> syn::Result<()> {
    let original = source();
    assert!(accepts(&original)?);
    rejects_global_transformations(&original)?;
    rejects_other_callback_retention(&original)
}

fn rejects_global_transformations(original: &str) -> syn::Result<()> {
    for (from, to) in [
        (
            "self.global_action_events.extend(events.iter().cloned());",
            "self.global_action_events.extend(events.iter().map(Clone::clone));",
        ),
        (
            "self.global_action_events.extend(events.iter().cloned());",
            "self.global_action_events.push(events[0].clone());",
        ),
        (
            "self.global_action_events.extend(events.iter().cloned());",
            "self.global_action_events.extend(events.into_iter());",
        ),
        (
            "self.global_action_events.extend(events.iter().cloned());",
            "self.other_events.extend(events.iter().cloned());",
        ),
    ] {
        assert!(
            !accepts(&original.replace(from, to))?,
            "accepted: {from} -> {to}"
        );
    }
    Ok(())
}

fn rejects_other_callback_retention(original: &str) -> syn::Result<()> {
    let other_callback = original.replace(
        "self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::Text, events.len());",
        "self.global_action_events.extend(events.iter().cloned()); self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::Text, events.len());",
    );
    assert!(!accepts(&other_callback)?);
    Ok(())
}

#[test]
fn rejects_extra_code_and_noncanonical_signatures() -> syn::Result<()> {
    let original = source();
    for (from, to) in [
        ("::std::result::Result::Ok(())", "Ok(())"),
        ("events.len()", "helper(events)"),
        ("self.callbacks", "other.callbacks"),
        ("self.callbacks.record", "self.callbacks.interpret"),
        ("std::vec::Vec", "LocalVec"),
        ("std::result::Result", "LocalResult"),
        (
            "type Error = std::convert::Infallible",
            "type Error = LocalError",
        ),
        (
            "fn dispatch_text_events",
            "#[custom] fn dispatch_text_events",
        ),
        ("fn dispatch_text_events", "fn dispatch_text_events<T>"),
        ("&mut self", "&self"),
        ("events: ", "mut events: "),
        ("katana_ui_core::", "local_core::"),
        ("impl ", "unsafe impl "),
    ] {
        assert!(
            !accepts(&original.replace(from, to))?,
            "accepted: {from} -> {to}"
        );
    }
    Ok(())
}

#[test]
fn rejects_missing_duplicate_and_extra_items() -> syn::Result<()> {
    let mut parsed: syn::ItemImpl = syn::parse_str(&source())?;
    parsed.items.pop();
    assert!(!is_observer(&parsed));
    let mut parsed: syn::ItemImpl = syn::parse_str(&source())?;
    parsed.items[2] = parsed.items[1].clone();
    assert!(!is_observer(&parsed));
    let mut parsed: syn::ItemImpl = syn::parse_str(&source())?;
    parsed.items.push(syn::parse_quote!(
        fn extra(&self) {
            self.payload();
        }
    ));
    assert!(!is_observer(&parsed));
    Ok(())
}

#[test]
fn real_launcher_source_has_the_closed_observer_shape() -> syn::Result<()> {
    let source =
        include_str!("../../../../../tools/kle-storybook/src/root_dispatch_evidence/dispatcher.rs");
    let file: syn::File = syn::parse_file(source)?;
    let implementations: Vec<_> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(value) => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(implementations.len(), 1);
    assert!(is_observer(implementations[0]));
    Ok(())
}

#[test]
fn rejects_attributes_on_each_record_expression_and_argument() -> syn::Result<()> {
    for (_, class, _) in CALLBACKS {
        let original = source();
        let class_path = format!("{ROOT}::EguiTextCommandSurfaceRootEventChildClass::{class}");
        for mutated in [
            original.replace(
                &format!("self.callbacks.record({class_path}"),
                &format!("#[cfg(any())] self.callbacks.record({class_path}"),
            ),
            original.replace(&class_path, &format!("#[custom] {class_path}")),
        ] {
            assert!(!accepts(&mutated)?, "accepted: {mutated}");
        }
    }
    Ok(())
}
