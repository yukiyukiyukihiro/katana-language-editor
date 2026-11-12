use std::collections::BTreeSet;

use super::super::super::artifact_model::{BranchCatalogArtifact, SourceClosureArtifact};
use super::super::super::source_requirement_alias_ledger::AliasEntry;
use super::super::helpers::{binding, matches_source_branch, unbound_branch};
use super::super::types::{RequirementBindingResult, RequirementBindingUnresolved};

pub(super) struct BindingAccumulator {
    bindings: Vec<super::super::types::RequirementBinding>,
    unresolved: Vec<RequirementBindingUnresolved>,
    bound_branch_ids: BTreeSet<String>,
    keys: BTreeSet<(String, String, String)>,
    alias_keys: BTreeSet<(String, String)>,
}

impl BindingAccumulator {
    pub(super) fn new(branches: &BranchCatalogArtifact) -> Result<Self, String> {
        let mut branch_ids = BTreeSet::new();
        for branch in &branches.branches {
            if !branch_ids.insert(branch.branch_id.as_str()) {
                return Err(format!("duplicate branch id: {}", branch.branch_id));
            }
        }
        Ok(Self {
            bindings: Vec::new(),
            unresolved: Vec::new(),
            bound_branch_ids: BTreeSet::new(),
            keys: BTreeSet::new(),
            alias_keys: BTreeSet::new(),
        })
    }

    pub(super) fn bind_entry(
        &mut self,
        entry: &AliasEntry,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
    ) -> Result<(), String> {
        if !self
            .alias_keys
            .insert((entry.requirement_id.clone(), entry.source_path.clone()))
        {
            return Err(format!(
                "duplicate requirement source key: {}:{}",
                entry.requirement_id, entry.source_path
            ));
        }
        let file = match Self::matching_file(entry, source) {
            Ok(file) => file,
            Err(reason) => {
                self.unresolved.push(unresolved_entry(entry, reason));
                return Ok(());
            }
        };
        self.bind_matching_file(entry, file, branches)
    }

    fn matching_file<'a>(
        entry: &AliasEntry,
        source: &'a SourceClosureArtifact,
    ) -> Result<&'a super::super::super::edge_model::SourceClosureFile, String> {
        let matching = source
            .files
            .iter()
            .filter(|file| file.path == entry.source_path)
            .collect::<Vec<_>>();
        match matching.as_slice() {
            [file] => Ok(file),
            [] => Err("source file not found".into()),
            _ => Err(format!(
                "source file is duplicated ({} records)",
                matching.len()
            )),
        }
    }

    fn bind_matching_file(
        &mut self,
        entry: &AliasEntry,
        file: &super::super::super::edge_model::SourceClosureFile,
        branches: &BranchCatalogArtifact,
    ) -> Result<(), String> {
        let matching = branches
            .branches
            .iter()
            .filter(|branch| matches_source_branch(entry, branch))
            .collect::<Vec<_>>();
        if matching.is_empty() {
            self.unresolved.push(unresolved_entry(
                entry,
                "no branch found in source file".into(),
            ));
            return Ok(());
        }
        for branch in matching {
            self.bind_branch(entry, file, branch)?;
        }
        Ok(())
    }

    fn bind_branch(
        &mut self,
        entry: &AliasEntry,
        file: &super::super::super::edge_model::SourceClosureFile,
        branch: &super::super::super::artifact_model::BranchRecord,
    ) -> Result<(), String> {
        let key = (
            entry.requirement_id.clone(),
            entry.source_path.clone(),
            branch.branch_id.clone(),
        );
        if !self.keys.insert(key) {
            return Err(format!(
                "duplicate requirement binding key: {}:{}:{}",
                entry.requirement_id, entry.source_path, branch.branch_id
            ));
        }
        self.bound_branch_ids.insert(branch.branch_id.clone());
        self.bindings.push(binding(entry, &file.sha256, branch));
        Ok(())
    }

    pub(super) fn finish(
        mut self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
    ) -> Result<RequirementBindingResult, String> {
        sort_bindings(&mut self.bindings);
        sort_unresolved(&mut self.unresolved);
        let unbound_branches = unbound_branches(branches, &self.bound_branch_ids);
        let mut result = RequirementBindingResult {
            root: source.root.clone(),
            bindings: self.bindings,
            unresolved: self.unresolved,
            unbound_branches,
            fingerprint: String::new(),
        };
        set_fingerprint(&mut result)?;
        Ok(result)
    }
}

fn sort_bindings(bindings: &mut [super::super::types::RequirementBinding]) {
    bindings.sort_by(|left, right| {
        (&left.requirement_id, &left.source_path, &left.branch_id).cmp(&(
            &right.requirement_id,
            &right.source_path,
            &right.branch_id,
        ))
    });
}

fn sort_unresolved(unresolved: &mut [RequirementBindingUnresolved]) {
    unresolved.sort_by(|left, right| {
        (
            &left.requirement_id,
            &left.source_path,
            &left.short_reference,
            &left.reason,
        )
            .cmp(&(
                &right.requirement_id,
                &right.source_path,
                &right.short_reference,
                &right.reason,
            ))
    });
}

fn unbound_branches(
    branches: &BranchCatalogArtifact,
    bound: &BTreeSet<String>,
) -> Vec<super::super::types::UnboundBranch> {
    let mut unbound = branches
        .branches
        .iter()
        .filter(|branch| !bound.contains(&branch.branch_id))
        .map(unbound_branch)
        .collect::<Vec<_>>();
    unbound.sort_by(|left, right| left.branch_id.cmp(&right.branch_id));
    unbound
}

fn set_fingerprint(result: &mut RequirementBindingResult) -> Result<(), String> {
    result.fingerprint = result
        .fingerprint_value()
        .map_err(|error| format!("serialize requirement binding fingerprint: {error}"))?;
    Ok(())
}

fn unresolved_entry(entry: &AliasEntry, reason: String) -> RequirementBindingUnresolved {
    RequirementBindingUnresolved {
        requirement_id: entry.requirement_id.clone(),
        short_reference: entry.short_reference.clone(),
        source_path: entry.source_path.clone(),
        reason,
    }
}
