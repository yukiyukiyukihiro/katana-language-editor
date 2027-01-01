use crate::WorkspaceBindingStamp;

#[derive(Clone, Default)]
pub(crate) enum ScrollBinding {
    #[default]
    Standalone,
    Workspace(WorkspaceBindingStamp),
}

impl PartialEq for ScrollBinding {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Standalone, Self::Standalone) => true,
            (Self::Workspace(left), Self::Workspace(right)) => left.same_navigation_binding(right),
            _ => false,
        }
    }
}

impl Eq for ScrollBinding {}

impl std::fmt::Debug for ScrollBinding {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("ScrollBinding(..)")
    }
}
