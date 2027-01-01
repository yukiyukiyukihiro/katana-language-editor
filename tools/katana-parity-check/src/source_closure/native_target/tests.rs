use super::*;

fn root() -> ManifestRoot {
    ManifestRoot {
        schema_version: "1".into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        katana_tree_fingerprint: "sha256:tree".into(),
        katana_external_ui_fingerprint: "sha256:external".into(),
        user_mandated_extensions_fingerprint: "sha256:user".into(),
        source_universe_fingerprint: "sha256:source-universe".into(),
        requirement_source_aliases_fingerprint: "sha256:aliases".into(),
        kle_tree_fingerprint: "sha256:kle".into(),
        kuc_tree_fingerprint: "sha256:kuc".into(),
        release_profile_matrix_fingerprint: "sha256:profile".into(),
        generator_fingerprint: "sha256:generator".into(),
        generated_at_utc: "1970-01-01T00:00:00Z".into(),
        static_leaf_count: None,
        expected_leaf_ids: None,
    }
}

const FIRST_BUTTON_LINE: usize = 52;
const LAST_BUTTON_LINE: usize = 60;

fn source_fixture() -> Vec<u8> {
    let button = [
        "                .add(egui::Button::new(",
        "                    egui::RichText::new(crate::i18n::I18nOps::get().menu.open_workspace.clone()),",
        "                ))",
        "                .clicked()",
        "            {",
        "                *self.action = crate::shell_ui::ShellUiOps::pick_open_workspace();",
        "            }",
        "            }",
        "            }",
    ];
    let mut lines = vec![""; FIRST_BUTTON_LINE - 1];
    lines.extend(button);
    assert_eq!(lines.len(), LAST_BUTTON_LINE);
    lines.join("\n").into_bytes()
}

fn locale_fixtures() -> Vec<LocaleSourceInput> {
    vec![
        (
            "de.json".into(),
            [
                br#"{"menu":{"open_workspace":"Arbeitsbereich "#.as_slice(),
                &[0xC3, 0xB6],
                br#"ffnen"}}"#.as_slice(),
            ]
            .concat(),
        ),
        (
            "en.json".into(),
            br#"{"menu":{"open_workspace":"Open Workspace"}}"#.to_vec(),
        ),
        (
            "ja.json".into(),
            [
                br#"{"menu":{"open_workspace":""#.as_slice(),
                &[
                    0xE3, 0x83, 0xAF, 0xE3, 0x83, 0xBC, 0xE3, 0x82, 0xAF, 0xE3, 0x82, 0xB9, 0xE3,
                    0x83, 0x9A, 0xE3, 0x83, 0xBC, 0xE3, 0x82, 0xB9, 0xE3, 0x82, 0x92, 0xE9, 0x96,
                    0x8B, 0xE3, 0x81, 0x8F,
                ],
                br#""}}"#.as_slice(),
            ]
            .concat(),
        ),
    ]
}

#[test]
fn generates_host_compatible_digest_only_record() -> Result<(), String> {
    let record = generate_from_bytes(&root(), &source_fixture(), &locale_fixtures())?;
    let json = serde_json::to_string(&record).map_err(|error| error.to_string())?;
    assert!(!json.contains("Open Workspace"));
    assert!(!json.contains("Arbeitsbereich"));
    assert!(!json.contains("AXButton"));
    assert_eq!(record.generated_by, GENERATED_BY);
    assert_eq!(record.profile_fingerprint, "sha256:profile");
    assert_eq!(record.name_digests.len(), 3);
    Ok(())
}

#[test]
fn rejects_a_changed_fixed_source_span() {
    assert!(
        generate_from_bytes(
            &root(),
            b"not the fixed Explorer source",
            &[(
                "en.json".into(),
                br#"{"menu":{"open_workspace":"Open Workspace"}}"#.to_vec()
            )]
        )
        .is_err()
    );
}

#[test]
fn rejects_empty_or_invalid_locale_labels() {
    let source = (1..=LAST_BUTTON_LINE)
        .map(|line| {
            if (FIRST_BUTTON_LINE..=LAST_BUTTON_LINE).contains(&line) {
                "egui::Button::new I18nOps::get().menu.open_workspace pick_open_workspace"
            } else {
                ""
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        generate_from_bytes(
            &root(),
            source.as_bytes(),
            &[(
                "ja.json".into(),
                br#"{"menu":{"open_workspace":""}}"#.to_vec()
            )]
        )
        .is_err()
    );
    assert!(
        generate_from_bytes(
            &root(),
            source.as_bytes(),
            &[("ja.json".into(), b"not json".to_vec())]
        )
        .is_err()
    );
}
