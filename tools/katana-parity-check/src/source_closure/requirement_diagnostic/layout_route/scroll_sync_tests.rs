use super::inspect;
use crate::source_closure::fixed_reference::SdkSourceRoot;

#[test]
fn fixed_split_toggle_links_both_host_transitions() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let route = inspect(|path| sdk.read(path))?;
    assert_eq!(route.sources.len(), 3);
    assert!(route.diagnostic_only && !route.execution_performed && !route.passing_claimed);
    let [enable, disable] = route.outcomes;
    assert!(!enable.resolved_setting_before_click && enable.host_override_after_click);
    assert!(disable.resolved_setting_before_click && !disable.host_override_after_click);

    let tampered = inspect(|path| {
        let bytes = sdk.read(path)?;
        let source = String::from_utf8(bytes).map_err(|error| error.to_string())?;
        Ok(source
            .replace("*self.on = !*self.on;", "*self.on = true;")
            .into_bytes())
    });
    assert!(matches!(tampered, Err(error) if error.contains("widgets/toggle/ui.rs")));
    Ok(())
}
