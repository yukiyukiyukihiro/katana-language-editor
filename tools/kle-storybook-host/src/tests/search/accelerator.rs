use crate::host::HostError;
use katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent as ToolbarEvent;

mod fixture;
mod lifecycle;
mod malformed;
mod transaction;

use fixture::{dispatch, host, pair, plain, search_state};

#[test]
fn declared_kuc_molecule_pair_opens_closes_and_reopens() -> Result<(), HostError> {
    let host = host()?;
    let before = host.state();
    for visible in [true, false, true] {
        dispatch(&host, pair(&host))?;
        let shared = host.shared();
        let state = shared.borrow();
        assert_eq!(state.search_visible, visible);
        assert_eq!(state.search_results.is_some(), visible);
        assert_eq!(state.active_match, visible.then_some(0));
        assert_eq!(state.search, Some(search_state()));
        assert!(state.search_navigation.pending().is_none());
        if let Some(results) = &state.search_results {
            assert_eq!(results.matches().len(), 2);
            assert_eq!(results.revision(), before.revision);
        }
        assert_eq!(host.state(), before);
    }
    Ok(())
}

#[test]
fn plain_molecule_activation_is_idempotent_open() -> Result<(), HostError> {
    let host = host()?;
    for _ in 0..3 {
        dispatch(&host, plain(&host))?;
        let shared = host.shared();
        let state = shared.borrow();
        assert!(state.search_visible);
        assert_eq!(state.search, Some(search_state()));
        assert_eq!(state.active_match, Some(0));
    }
    Ok(())
}

#[test]
fn multiple_real_pairs_each_toggle_once_with_plain_activations() -> Result<(), HostError> {
    let host = host()?;
    let mut events = pair(&host);
    events.extend(pair(&host));
    dispatch(&host, events)?;
    assert!(!host.shared().borrow().search_visible);
    let mut events = pair(&host);
    events.extend(plain(&host));
    events.extend(pair(&host));
    dispatch(&host, events)?;
    assert!(!host.shared().borrow().search_visible);
    let mut events = pair(&host);
    events.extend(pair(&host));
    events.extend(plain(&host));
    dispatch(&host, events)?;
    assert!(host.shared().borrow().search_visible);
    Ok(())
}

#[test]
fn opening_without_search_state_creates_defaults() -> Result<(), HostError> {
    let host = host()?;
    host.shared().borrow_mut().search = None;
    dispatch(&host, pair(&host))?;
    let shared = host.shared();
    let state = shared.borrow();
    assert!(state.search_visible);
    assert_eq!(state.search, Some(Default::default()));
    assert!(
        state
            .search_results
            .as_ref()
            .is_some_and(|results| results.matches().is_empty())
    );
    assert_eq!(state.active_match, None);
    Ok(())
}
