use crate::TextTabGroup;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabDragReorder {
    pub from: usize,
    pub to: usize,
    pub new_group_id: Option<Option<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TabDragResolveError {
    #[error("source index {index} is outside documents length {documents_len}")]
    InvalidSource { index: usize, documents_len: usize },
    #[error(
        "visible index {index} at position {position} is outside documents length {documents_len}"
    )]
    InvalidVisibleIndex {
        position: usize,
        index: usize,
        documents_len: usize,
    },
    #[error("drop boundary {boundary} is outside visible length {visible_len}")]
    InvalidBoundary { boundary: usize, visible_len: usize },
    #[error("source index {index} is not visible")]
    InvisibleSource { index: usize },
}

impl TabDragReorder {
    /// 検証済みの可視境界を意味操作へ変換する。UI admissionや保存は行わない。
    pub fn resolve(
        documents: &[PathBuf],
        groups: &[TextTabGroup],
        visible: &[usize],
        source: usize,
        boundary: usize,
        source_is_virtual: bool,
    ) -> Result<Option<Self>, TabDragResolveError> {
        validate_input(documents.len(), visible, source, boundary)?;
        if visible.is_empty() {
            return Ok(None);
        }
        let group = target_group(documents, groups, visible, boundary, source_is_virtual);
        let to = visible.get(boundary).copied().unwrap_or(documents.len());
        Ok(build_plan(source, to, group, &documents[source], groups))
    }
}

fn validate_input(
    documents_len: usize,
    visible: &[usize],
    source: usize,
    boundary: usize,
) -> Result<(), TabDragResolveError> {
    if source >= documents_len {
        return Err(TabDragResolveError::InvalidSource {
            index: source,
            documents_len,
        });
    }
    validate_visible(documents_len, visible)?;
    if boundary > visible.len() {
        return Err(TabDragResolveError::InvalidBoundary {
            boundary,
            visible_len: visible.len(),
        });
    }
    if !visible.is_empty() && !visible.contains(&source) {
        return Err(TabDragResolveError::InvisibleSource { index: source });
    }
    Ok(())
}

fn validate_visible(documents_len: usize, visible: &[usize]) -> Result<(), TabDragResolveError> {
    for (position, &index) in visible.iter().enumerate() {
        if index >= documents_len {
            return Err(TabDragResolveError::InvalidVisibleIndex {
                position,
                index,
                documents_len,
            });
        }
    }
    Ok(())
}

fn target_group(
    documents: &[PathBuf],
    groups: &[TextTabGroup],
    visible: &[usize],
    boundary: usize,
    source_is_virtual: bool,
) -> Option<String> {
    if source_is_virtual || boundary == 0 || boundary == visible.len() {
        return None;
    }
    let before = documents[visible[boundary - 1]].display().to_string();
    let after = documents[visible[boundary]].display().to_string();
    groups
        .iter()
        .find(|group| group.members.contains(&before) && group.members.contains(&after))
        .map(|group| group.id.clone())
}

fn build_plan(
    source: usize,
    to: usize,
    group: Option<String>,
    path: &std::path::Path,
    groups: &[TextTabGroup],
) -> Option<TabDragReorder> {
    let destination = if source != to && source.checked_add(1) != Some(to) {
        to
    } else if membership_change_needed(groups, &path.display().to_string(), group.as_deref()) {
        source
    } else {
        return None;
    };
    Some(TabDragReorder {
        from: source,
        to: destination,
        new_group_id: Some(group),
    })
}

fn membership_change_needed(groups: &[TextTabGroup], path: &str, group: Option<&str>) -> bool {
    match group {
        Some(id) => !groups
            .iter()
            .find(|group| group.id == id)
            .is_some_and(|group| group.members.iter().any(|member| member == path)),
        None => groups
            .iter()
            .any(|group| group.members.iter().any(|member| member == path)),
    }
}

#[cfg(test)]
mod tests;
