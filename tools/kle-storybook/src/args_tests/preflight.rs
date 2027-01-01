use super::{StorybookArgs, StorybookMode};

#[test]
fn local_preflight_modes_keep_the_contract_suite_and_motion_stages_whole() -> Result<(), String> {
    let contract = StorybookArgs::parse(["--contract-preflight"].into_iter().map(str::to_owned))?;
    assert_eq!(contract.mode, StorybookMode::ContractPreflight);
    let motion = StorybookArgs::parse(["--motion-preflight"].into_iter().map(str::to_owned))?;
    assert_eq!(motion.mode, StorybookMode::MotionPreflight);
    assert_eq!(
        motion.resolved_frames(),
        crate::functional_cases::PreparedMedia::stage_count()
    );
    for mode in ["--contract-preflight", "--motion-preflight"] {
        let args = [
            mode,
            "--workspace-path",
            "workspace",
            "--functional-case",
            "bold-history",
        ];
        assert!(matches!(
            StorybookArgs::parse(args.into_iter().map(str::to_owned)),
            Err(error) if error.contains("requires a functional check or motion mode")
        ));
    }
    Ok(())
}
