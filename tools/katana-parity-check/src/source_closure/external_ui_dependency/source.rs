mod archive;
#[cfg(test)]
mod archive_tests;
mod checksum;
mod cursor_entry;
mod definition;
mod editor_input_entry;
#[cfg(test)]
mod inventory_archive_tests;
#[cfg(test)]
mod inventory_tests;
mod path_validation;
#[cfg(test)]
mod path_validation_tests;
#[path = "source/pipeline.rs"]
mod pipeline;
#[cfg(test)]
mod registry_source_tests;
mod semantic;
mod source_tree;
#[path = "source/typed_definitions.rs"]
mod typed_definitions;
#[path = "source/typed_tab_construction.rs"]
mod typed_tab_construction;

pub(super) use archive::read_named_verified_bytes;
pub(super) use cursor_entry::capture as capture_cursor_entry;
pub(super) use cursor_entry::epaint as epaint_cursor;
pub(in crate::source_closure) use cursor_entry::{
    CursorSourceSpan, FIXED_EGUI_ARCHIVE_SHA256, FIXED_EGUI_LOCK_SHA256, reviewed_cursor_source,
};
#[cfg(test)]
pub(super) use definition::DependencyDefinitionVisitor;
pub(super) use editor_input_entry::capture as capture_editor_input_entries;
pub(in crate::source_closure) use editor_input_entry::{
    EditorInputRegistryProof, RegistryInputSourceProof,
};
#[cfg(test)]
use pipeline::parse_sources;
pub(super) use pipeline::{captured_dependency_sources, dependency_sources};
pub(super) use typed_definitions::collect;
pub(super) use typed_tab_construction::capture_tab_filter;
