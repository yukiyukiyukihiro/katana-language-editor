mod archive;
#[cfg(test)]
mod archive_tests;
mod checksum;
mod definition;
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

pub(super) use archive::read_verified_bytes;
#[cfg(test)]
pub(super) use definition::DependencyDefinitionVisitor;
#[cfg(test)]
use pipeline::parse_sources;
pub(super) use pipeline::{captured_dependency_sources, dependency_sources};
pub(super) use typed_definitions::collect;
pub(super) use typed_tab_construction::capture_tab_filter;
