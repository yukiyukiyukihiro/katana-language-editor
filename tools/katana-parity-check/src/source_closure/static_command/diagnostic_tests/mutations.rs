pub(super) fn save_index(
    routes: &[crate::source_closure::source_action_binding::SourceActionRouteCandidate],
) -> Result<usize, String> {
    routes
        .iter()
        .position(|route| {
            route.action_variant == "SaveDocument"
                && route.construction.path.ends_with("/file_commands.rs")
        })
        .ok_or_else(|| "missing real file.save T3 route".into())
}

pub(super) fn remove_save(
    routes: &mut Vec<crate::source_closure::source_action_binding::SourceActionRouteCandidate>,
) -> Result<(), String> {
    routes.remove(save_index(routes)?);
    Ok(())
}

pub(super) fn add_fifth_route(
    routes: &mut Vec<crate::source_closure::source_action_binding::SourceActionRouteCandidate>,
) -> Result<(), String> {
    add_route(routes, "CloseActiveDocument")
}

pub(super) fn add_sixth_route(
    routes: &mut Vec<crate::source_closure::source_action_binding::SourceActionRouteCandidate>,
) -> Result<(), String> {
    add_fifth_route(routes)?;
    add_route(routes, "PickOpenWorkspace")
}

pub(super) fn add_route(
    routes: &mut Vec<crate::source_closure::source_action_binding::SourceActionRouteCandidate>,
    name: &str,
) -> Result<(), String> {
    let i = save_index(routes)?;
    let mut forged = routes.get(i).ok_or("missing save")?.clone();
    forged.action_variant = name.into();
    routes.push(forged);
    Ok(())
}

pub(super) fn swap_arm(
    routes: &mut [crate::source_closure::source_action_binding::SourceActionRouteCandidate],
) -> Result<(), String> {
    let i = save_index(routes)?;
    let close = routes
        .iter()
        .find(|route| {
            route.action_variant == "CloseWorkspace"
                && route.construction.path.ends_with("/file_commands.rs")
        })
        .ok_or("missing close")?;
    let dispatch = close.dispatch.clone();
    let pattern = close.dispatch_variant_pattern.clone();
    let save = routes.get_mut(i).ok_or("missing save")?;
    save.dispatch = dispatch;
    save.dispatch_variant_pattern = pattern;
    Ok(())
}

pub(super) fn swap_construction_owner(
    routes: &mut [crate::source_closure::source_action_binding::SourceActionRouteCandidate],
) -> Result<(), String> {
    let i = save_index(routes)?;
    let save = routes.get_mut(i).ok_or("missing save")?;
    save.construction.path = save
        .construction
        .path
        .replace("file_commands", "view_commands");
    Ok(())
}

pub(super) fn swap_route_dispatch(
    routes: &mut [crate::source_closure::source_action_binding::SourceActionRouteCandidate],
    target_variant: &str,
    donor_variant: &str,
) -> Result<(), String> {
    let donor = routes
        .iter()
        .find(|route| {
            route.action_variant == donor_variant
                && route.construction.path.ends_with("/file_commands.rs")
        })
        .ok_or("missing dispatch donor")?;
    let dispatch = donor.dispatch.clone();
    let pattern = donor.dispatch_variant_pattern.clone();
    let target = routes
        .iter_mut()
        .find(|route| {
            route.action_variant == target_variant
                && route.construction.path.ends_with("/file_commands.rs")
        })
        .ok_or("missing dispatch target")?;
    target.dispatch = dispatch;
    target.dispatch_variant_pattern = pattern;
    Ok(())
}
