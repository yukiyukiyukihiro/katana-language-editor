use super::{
    ActionOriginsArtifact, BranchRecord, SourceActionFact, StructuredLeafCandidate, fixed_source,
    sha256_hex,
};

pub(super) const EDITOR_PATH: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";
pub(super) const EDITOR_SHA: &str =
    "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71";
const EDITOR_INPUT_LINES: &[(usize, &str)] = &[
    (14, "buffer: &mut String,"),
    (38, "let editable = !doc.is_reference;"),
    (51, "let text_edit = egui::TextEdit::multiline(buffer)"),
    (53, ".interactive(editable)"),
    (66, "let text_output = text_edit.show(ui);"),
    (67, "let response = text_output.response;"),
    (164, "let text_changed = response.changed();"),
];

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
    ime_fingerprint: &'static str,
    id: &'static str,
    excerpt: &'static str,
    lines: (usize, usize),
}

pub(super) const BRANCHES: &[BranchPin] = &[
    BranchPin {
        fingerprint: "sha256:e6fd9d89b12be54aa304e92c4e710a4307a0e5e4f6e170b9f93d082925f673ef",
        ime_fingerprint: "sha256:e56cd0756fe341b0b7b7a92e312d207e5bbf8514c885eae1b2776e174dce836e",
        id: "branch:sha256:403284350235ab08c6f07ea0ee9d5aec18549b50f2f2cb512f665a3f431b8b68",
        excerpt: "sha256:1c571cc3a20f090632f023deff6efa5298866b74264b169c77aa03cf88b6194e",
        lines: (183, 185),
    },
    BranchPin {
        fingerprint: "sha256:223a390963f67096a4dd4e331830a04231476041d2f95dfd68cdb68b83898f87",
        ime_fingerprint: "sha256:eec57102174be11a150b07bf5b30b6199cc728126de2ac0fb738b719f756bc4f",
        id: "branch:sha256:9558fb54d0b90cc22d79d9870c1395ab86d2e85329904f26558a3c510056ce0f",
        excerpt: "sha256:4e9dde8bedcd27d9537a8ffb1ceceb388b3b6ab01a6d84074e14fba59f603f0c",
        lines: (183, 185),
    },
    BranchPin {
        fingerprint: "sha256:a37f35918b0d29041ba1636c4c9ef7dd125d764cc73b0af58ae3db7ced9f3a5d",
        ime_fingerprint: "sha256:7f393fe94eca14f8dbf6b252a25aacc954a48f6c8d21fb5bf193d48110f2ee2c",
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
    let binding = &candidate.requirement_binding;
    let pin = BRANCHES
        .iter()
        .find(|pin| match binding.requirement_id.as_str() {
            "text.editable" => pin.fingerprint == candidate.identity_fingerprint,
            "text.ime-commit" => pin.ime_fingerprint == candidate.identity_fingerprint,
            _ => false,
        })
        .ok_or("unreviewed text edit source candidate")?;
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
    if EDITOR_INPUT_LINES
        .iter()
        .any(|&(line, expected)| editor.lines().nth(line - 1).map(str::trim) != Some(expected))
    {
        return Err("reviewed text edit buffer or response source differs".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "reviewed_text_edit_source_tests.rs"]
mod tests;
