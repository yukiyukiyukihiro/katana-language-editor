use super::{
    Rc, RefCell, SearchOptionKind, Strip, TestResult, WorkspaceAppOwner, consume, effect, search,
};

pub(super) fn configure_search(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> TestResult {
    consume(effect(
        owner,
        search(vec![
            Strip::SearchQueryChanged("a|b".into()),
            Strip::ReplaceValueChanged("replacement".into()),
            Strip::SearchOptionChanged {
                option: SearchOptionKind::UseRegex,
                enabled: true,
            },
            Strip::SearchOptionChanged {
                option: SearchOptionKind::MatchCase,
                enabled: true,
            },
        ]),
    )?)
}

pub(super) fn rejected_batch() -> super::EventBatch {
    let mut rejected = search(vec![Strip::SearchQueryChanged("leak".into())]);
    rejected.toolbar.push(
        katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::DropdownItemActivated {
            action_id: "unsupported".into(),
            item_id: "unsupported".into(),
        },
    );
    rejected
}
