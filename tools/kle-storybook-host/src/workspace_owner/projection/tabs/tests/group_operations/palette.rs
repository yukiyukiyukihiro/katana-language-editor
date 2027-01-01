use super::*;
use katana_ui_core::egui::text_command_surface::TabStripSwatchTarget;

const HEX_COLORS: [&str; 7] = [
    "#4A90D9", "#D94A4A", "#4AD97A", "#D9A04A", "#9B59B6", "#F1C40F", "#1ABC9C",
];

#[test]
fn recolor_targets_match_the_seven_ordered_palette_choices() -> TestResult {
    let case = Case::new(Some(0), false)?;
    assert_eq!(case.colors.len(), HEX_COLORS.len());
    for (target, hex) in case.colors.iter().zip(HEX_COLORS) {
        assert_eq!(
            target,
            &TabStripSwatchTarget::from_opaque_bytes(hex.as_bytes())
        );
    }
    Ok(())
}

#[test]
fn recolor_changes_only_to_an_offered_swatch_and_rejects_foreign_swatch() -> TestResult {
    for (index, hex) in HEX_COLORS.into_iter().enumerate() {
        assert_recolor(index, hex)?;
    }
    let mut case = Case::new(Some(0), false)?;
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(
            1,
            TabStripProposalOperation::RecolorGroup {
                group: case.groups[0].clone(),
                swatch: TabStripSwatchTarget::from_opaque_bytes(b"#ABCDEF"),
            }
        ),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::UnknownTarget);
    assert_unchanged(&case, &before)
}

fn assert_recolor(index: usize, hex: &str) -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::RecolorGroup {
            group: case.groups[0].clone(),
            swatch: case.colors[index].clone(),
        },
    )?;
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().groups.groups()[0].color_hex, hex);
    assert_eq!(
        persisted_session(&case)?
            .pointer("/groups/0/color_hex")
            .and_then(serde_json::Value::as_str),
        Some(hex)
    );
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Recolor { id, color_hex }),
        WorkspaceTabOutcome::Group(crate::WorkspaceOperation {
            outcome: Ok(_),
            ..
        })] if id == "g" && color_hex == hex
    ));
    Ok(())
}

#[test]
fn recoloring_to_current_value_with_fresh_nonce_does_not_save_again() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::RecolorGroup {
            group: case.groups[0].clone(),
            swatch: case.colors[0].clone(),
        },
    )?;
    case.advance_workspace_update()?;
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Recolor { color_hex, .. }),
        WorkspaceTabOutcome::Group(crate::WorkspaceOperation { outcome: Ok(_), .. })
    ] if color_hex == HEX_COLORS[0]));
    let before = case.snapshot()?.files;
    case.accepted(
        2,
        TabStripProposalOperation::RecolorGroup {
            group: case.groups[0].clone(),
            swatch: case.colors[0].clone(),
        },
    )?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Unchanged]
    ));
    assert_eq!(case.snapshot()?.files, before);
    Ok(())
}

#[test]
fn palette_rgba_values_match_the_fixed_reference_colors() {
    let expected = [
        [74, 144, 217, 255],
        [217, 74, 74, 255],
        [74, 217, 122, 255],
        [217, 160, 74, 255],
        [155, 89, 182, 255],
        [241, 196, 15, 255],
        [26, 188, 156, 255],
    ];
    let choices = super::super::super::palette::PaletteChoice::all();
    assert_eq!(choices.len(), expected.len());
    for (choice, expected) in choices.iter().zip(expected) {
        assert_eq!(
            [
                choice.color.red,
                choice.color.green,
                choice.color.blue,
                choice.color.alpha
            ],
            expected
        );
    }
}
