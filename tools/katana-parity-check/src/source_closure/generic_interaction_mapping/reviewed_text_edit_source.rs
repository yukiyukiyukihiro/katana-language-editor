use super::{
    ActionOriginsArtifact, BranchRecord, SourceActionFact, StructuredLeafCandidate, sha256_hex,
};

pub(super) const EDITOR_PATH: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";
pub(super) const EDITOR_SHA: &str =
    "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71";
const CHANGED_RESPONSE_LINE: usize = 164;

struct ActionPin {
    path: &'static str,
    sha: &'static str,
    span: &'static str,
    line: usize,
    snippet: &'static str,
}

const DEFINITION: ActionPin = ActionPin {
    path: "crates/katana-ui/src/app_action_types.rs",
    sha: "sha256:aa8ba0dd7834c1040c946675d89491262bcafbd2e73756a2eca2d27d1fba78e5",
    span: "katana:crates/katana-ui/src/app_action_types.rs:40:4-40:24",
    line: 40,
    snippet: "UpdateBuffer(String),",
};
const CONSTRUCTION: ActionPin = ActionPin {
    path: EDITOR_PATH,
    sha: EDITOR_SHA,
    span: "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:184:26-184:65",
    line: 184,
    snippet: "*action = AppAction::UpdateBuffer(buffer.clone());",
};
const DISPATCH: ActionPin = ActionPin {
    path: "crates/katana-ui/src/app/action/dispatch.rs",
    sha: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
    span: "katana:crates/katana-ui/src/app/action/dispatch.rs:58:12-58:71",
    line: 58,
    snippet: "AppAction::UpdateBuffer(c) => self.handle_update_buffer(c),",
};

pub(super) struct BranchPin {
    fingerprint: &'static str,
    id: &'static str,
    excerpt: &'static str,
    lines: (usize, usize),
}

pub(super) const BRANCHES: &[BranchPin] = &[
    BranchPin {
        fingerprint: "sha256:666fe6456ba7e31245219c1aee6f27effc071b97f44929da4a724fc4d0fcb8f7",
        id: "branch:sha256:403284350235ab08c6f07ea0ee9d5aec18549b50f2f2cb512f665a3f431b8b68",
        excerpt: "sha256:1c571cc3a20f090632f023deff6efa5298866b74264b169c77aa03cf88b6194e",
        lines: (183, 185),
    },
    BranchPin {
        fingerprint: "sha256:6ff2495d39eabf309a5efa4f3dc0ea5ccb09a918916e090592e626d9bd8efe0e",
        id: "branch:sha256:9558fb54d0b90cc22d79d9870c1395ab86d2e85329904f26558a3c510056ce0f",
        excerpt: "sha256:4e9dde8bedcd27d9537a8ffb1ceceb388b3b6ab01a6d84074e14fba59f603f0c",
        lines: (183, 185),
    },
    BranchPin {
        fingerprint: "sha256:b1b0f760898f53c32c987060a7060984f722d2de2d369a77a3bb0630d938016b",
        id: "branch:sha256:85ae58bab3934e27114149e6dc1aec65a6fea6b86c6232eb5d711dced4e67d8b",
        excerpt: "sha256:40c8c4126f7d0838c8adb63deceb05d5da02e5fd691263bfaa1e38004a9b0536",
        lines: (178, 185),
    },
];

pub(in crate::source_closure) fn matches_reviewed_host_update(
    fingerprint: &str,
    branch_ids: &[String],
    anchor: (&str, &str, (usize, usize), &str),
) -> bool {
    let (path, sha, lines, excerpt) = anchor;
    path == EDITOR_PATH
        && sha == EDITOR_SHA
        && BRANCHES.iter().any(|pin| {
            pin.fingerprint == fingerprint
                && branch_ids == [pin.id]
                && pin.lines == lines
                && pin.excerpt == excerpt
        })
}

pub(super) fn verify_candidate(
    candidate: &StructuredLeafCandidate,
    branches: &[BranchRecord],
) -> Result<(), String> {
    let pin = BRANCHES
        .iter()
        .find(|pin| pin.fingerprint == candidate.identity_fingerprint)
        .ok_or("unreviewed text edit source candidate")?;
    let binding = &candidate.requirement_binding;
    if binding.branch_id != pin.id
        || binding.source_path != EDITOR_PATH
        || binding.source_sha256 != EDITOR_SHA
        || binding.source_excerpt_sha256 != pin.excerpt
        || (binding.span_start_line, binding.span_end_line) != pin.lines
    {
        return Err("reviewed text edit source candidate identity differs".into());
    }
    verify_branch(pin, branches)?;
    for (pin, fact) in [
        (&DEFINITION, &candidate.route.definition),
        (&CONSTRUCTION, &candidate.route.construction),
        (&DISPATCH, &candidate.route.dispatch),
    ] {
        verify_action_fact(pin, fact)?;
    }
    Ok(())
}

fn verify_branch(pin: &BranchPin, branches: &[BranchRecord]) -> Result<(), String> {
    let mut matches = branches.iter().filter(|branch| branch.branch_id == pin.id);
    let branch = matches
        .next()
        .ok_or("reviewed text edit branch is missing")?;
    if matches.next().is_some()
        || branch.file != EDITOR_PATH
        || branch.source_excerpt_sha256 != pin.excerpt
        || (branch.span.start_line, branch.span.end_line) != pin.lines
        || sha256_hex(branch.condition.as_bytes()) != pin.excerpt
    {
        return Err("reviewed text edit branch source differs".into());
    }
    Ok(())
}

fn verify_action_fact(pin: &ActionPin, fact: &SourceActionFact) -> Result<(), String> {
    if fact.path != pin.path || fact.sha256 != pin.sha || fact.span != pin.span {
        return Err(format!(
            "reviewed text edit action fact differs: {}",
            pin.path
        ));
    }
    Ok(())
}

pub(super) fn verify_action_origins(actions: &ActionOriginsArtifact) -> Result<(), String> {
    let mut matches = actions
        .actions
        .iter()
        .filter(|origin| origin.action_id == "AppAction::UpdateBuffer");
    let origin = matches
        .next()
        .ok_or("reviewed UpdateBuffer action origin is missing")?;
    let variant = format!("variant_span={}", DEFINITION.span);
    let construction = format!("span={}", CONSTRUCTION.span);
    if matches.next().is_some()
        || !origin
            .definition_span
            .split(';')
            .any(|field| field == variant)
        || !origin
            .construction_sites
            .iter()
            .any(|site| site.split(';').any(|field| field == construction))
    {
        return Err("reviewed UpdateBuffer action origin differs".into());
    }
    Ok(())
}

pub(super) fn verify_action_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    for pin in [&DEFINITION, &CONSTRUCTION, &DISPATCH] {
        let source = fixed_source(sources, pin.path, pin.sha)?;
        if source.lines().nth(pin.line - 1).map(str::trim) != Some(pin.snippet) {
            return Err(format!(
                "reviewed text edit source line differs: {}",
                pin.path
            ));
        }
    }
    let editor = fixed_source(sources, EDITOR_PATH, EDITOR_SHA)?;
    if editor.lines().nth(CHANGED_RESPONSE_LINE - 1).map(str::trim)
        != Some("let text_changed = response.changed();")
    {
        return Err("reviewed text edit response predicate differs".into());
    }
    Ok(())
}

pub(super) fn fixed_source<'a>(
    sources: &[(&str, &str, &'a str)],
    path: &str,
    sha: &str,
) -> Result<&'a str, String> {
    let mut matching = sources
        .iter()
        .filter(|(candidate, _, _)| *candidate == path);
    let (_, digest, source) = matching
        .next()
        .ok_or("reviewed text edit source is missing")?;
    if matching.next().is_some() || *digest != sha || sha256_hex(source.as_bytes()) != sha {
        return Err(format!(
            "reviewed text edit source identity differs: {path}"
        ));
    }
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::{CONSTRUCTION, DEFINITION, DISPATCH, SourceActionFact, verify_action_fact};

    #[test]
    fn reviewed_update_buffer_requires_the_pinned_construction_span_and_digest() {
        let mut fact = SourceActionFact {
            path: CONSTRUCTION.path.into(),
            sha256: CONSTRUCTION.sha.into(),
            span: CONSTRUCTION.span.into(),
        };
        assert!(verify_action_fact(&CONSTRUCTION, &fact).is_ok());
        assert!(verify_action_fact(&DISPATCH, &fact).is_err());
        assert!(verify_action_fact(&DEFINITION, &fact).is_err());
        fact.span = fact.span.replace("184:26", "182:26");
        assert!(verify_action_fact(&CONSTRUCTION, &fact).is_err());
    }
}
