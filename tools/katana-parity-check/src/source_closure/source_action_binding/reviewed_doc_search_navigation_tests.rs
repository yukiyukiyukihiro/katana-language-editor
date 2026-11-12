use super::*;

fn fact(site: &ActionSite) -> SourceActionFact {
    SourceActionFact {
        path: site.path.into(),
        sha256: site.sha256.into(),
        span: site.span.into(),
    }
}

fn binding(handler: &HandlerBranches) -> RequirementBinding {
    let (id, (start, end), excerpt) = handler.branches[0];
    RequirementBinding {
        requirement_id: handler.requirement.into(),
        short_reference: handler.path.into(),
        source_path: handler.path.into(),
        source_sha256: handler.sha256.into(),
        branch_id: id.into(),
        span_start_line: start,
        span_end_line: end,
        source_excerpt_sha256: excerpt.into(),
    }
}

#[test]
fn search_buttons_and_keys_keep_their_direction_and_handler() -> Result<(), &'static str> {
    let [next, previous] = NAVIGATION else {
        return Err("expected two search directions");
    };
    for (route, other) in [(next, previous), (previous, next)] {
        for site in [&route.button, &route.keyboard] {
            assert_direction(route, other, &fact(site));
        }
    }
    Ok(())
}

fn assert_direction(route: &Navigation, other: &Navigation, origin: &SourceActionFact) {
    let handler = binding(&route.handler);
    let dispatch = fact(&route.dispatch);
    assert!(accepts_handler(route.action, origin, &dispatch, &handler));
    assert!(!accepts_handler(
        route.action,
        origin,
        &fact(&other.dispatch),
        &handler
    ));
    assert!(!accepts_handler(
        route.action,
        origin,
        &dispatch,
        &binding(&other.handler)
    ));
}

#[test]
fn navigation_sites_do_not_supply_open_close_or_disabled_control_requirements() {
    for route in NAVIGATION {
        for site in [&route.button, &route.keyboard] {
            let origin = fact(site);
            for requirement in [
                "search.open-focus",
                "search.escape-close",
                "search.zero-result",
            ] {
                assert!(!accepts_requirement(route.action, &origin, requirement));
            }
            assert!(accepts_requirement(route.action, &origin, REQUIREMENT));
        }
    }
}

#[test]
fn changing_the_query_does_not_prove_focus_or_escape() {
    let action = "DocSearchQueryChanged";
    let mut origin = fact(&QUERY_EDIT);
    for requirement in ["search.open-focus", "search.escape-close"] {
        assert!(!accepts_requirement(action, &origin, requirement));
    }
    assert!(accepts_requirement(action, &origin, "search.query-filter"));
    origin.span.push_str("-different");
    assert!(accepts_requirement(action, &origin, "search.open-focus"));
}
