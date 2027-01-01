const PINNED_FAMILY: &[&str] = &["egui", "epaint", "ecolor", "emath", "epaint_default_fonts"];

pub(super) struct LockedHistoryManifest;

impl LockedHistoryManifest {
    pub(super) fn validate(source: &str) -> Result<(), String> {
        let manifest: toml::Value = toml::from_str(source)
            .map_err(|error| format!("locked-history manifest is invalid TOML: {error}"))?;
        validate_no_dependency_overrides(&manifest)?;
        let package = manifest
            .get("package")
            .and_then(toml::Value::as_table)
            .ok_or("locked-history manifest is missing [package]")?;
        if package.get("publish").and_then(toml::Value::as_bool) != Some(false) {
            return Err("locked-history package must set publish = false".into());
        }
        validate_pinned_dependencies(&manifest)
    }
}

fn validate_no_dependency_overrides(manifest: &toml::Value) -> Result<(), String> {
    if manifest.get("patch").is_some()
        || manifest.get("replace").is_some()
        || manifest
            .get("workspace")
            .is_some_and(|workspace| workspace.get("patch").is_some())
    {
        return Err("locked-history manifest must not override registry dependencies".into());
    }
    Ok(())
}

fn validate_pinned_dependencies(manifest: &toml::Value) -> Result<(), String> {
    let dev = manifest
        .get("dev-dependencies")
        .and_then(toml::Value::as_table)
        .ok_or("locked-history manifest is missing [dev-dependencies]")?;
    if dev.len() != PINNED_FAMILY.len() {
        return Err(
            "locked-history must contain exactly the five pinned UI family dependencies".into(),
        );
    }
    for name in PINNED_FAMILY {
        validate_pinned_dependency(dev, name)?;
    }
    validate_egui_features(dev)
}

fn validate_pinned_dependency(
    dev: &toml::map::Map<String, toml::Value>,
    name: &str,
) -> Result<(), String> {
    let dependency = dev
        .get(name)
        .and_then(toml::Value::as_table)
        .ok_or_else(|| format!("locked-history manifest is missing pinned {name}"))?;
    let keys: &[&str] = if name == "egui" {
        &["version", "default-features", "features"]
    } else {
        &["version"]
    };
    if dependency.keys().any(|key| !keys.contains(&key.as_str())) {
        return Err(format!(
            "locked-history {name} must use only registry dependency keys"
        ));
    }
    if dependency.get("version").and_then(toml::Value::as_str) != Some("=0.36.1") {
        return Err(format!("locked-history {name} must be pinned to =0.36.1"));
    }
    Ok(())
}

fn validate_egui_features(dev: &toml::map::Map<String, toml::Value>) -> Result<(), String> {
    let egui = dev
        .get("egui")
        .and_then(toml::Value::as_table)
        .ok_or("locked-history manifest is missing pinned egui")?;
    if egui.get("default-features").and_then(toml::Value::as_bool) != Some(false)
        || !egui
            .get("features")
            .and_then(toml::Value::as_array)
            .is_some_and(|features| {
                features.len() == 1
                    && features.first().and_then(toml::Value::as_str) == Some("default_fonts")
            })
    {
        return Err("locked-history egui must disable defaults and enable default_fonts".into());
    }
    Ok(())
}
