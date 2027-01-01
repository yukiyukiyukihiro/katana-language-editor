use super::{
    model::{OrderedRegistration, RequirementRef, SaveRouteProof, SelectionProgramProof},
    pins,
    source::digest,
};

pub(super) fn source_route(
    registration: &OrderedRegistration,
    requirement: &RequirementRef,
    selection: &SelectionProgramProof,
    route: &SaveRouteProof,
) -> Result<(String, String), String> {
    let registration_identity = digest(&(
        "kle.static-command-registration.v1",
        pins::REVISION,
        &registration.id,
        &registration.construction_item,
        &registration.fields,
    ))?;
    let source_route_identity = digest(&(
        "kle.static-command-source-identity.v1",
        pins::REVISION,
        &requirement.row_identity,
        &requirement.reference_identity,
        &registration.id,
        &registration_identity,
        selection,
        route,
    ))?;
    Ok((registration_identity, source_route_identity))
}
