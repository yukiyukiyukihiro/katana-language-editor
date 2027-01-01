mod index;
#[path = "syntax_sites/visitor.rs"]
mod visitor;

pub(crate) use index::{BranchSyntaxIndex, SourceSiteKey};

#[cfg(test)]
#[path = "syntax_sites_tests.rs"]
mod tests;
