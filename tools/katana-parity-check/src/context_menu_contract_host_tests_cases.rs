#[test]
fn accepts_complete_host_e2e_scope_fixture() -> Result<(), String> {
    let fixture = HostE2eFixture::new()?;
    ContextMenuContractAudit::validate_actual_input_contract_at(
        &ContextMenuContractEntries::leaves(),
        &fixture.root,
    )
    .map_err(|error| format!("complete host fixture was rejected: {error}"))
}

#[test]
fn rejects_host_e2e_scope_without_overflow_contract() -> Result<(), String> {
    let fixture = HostE2eFixture::new()?;
    write_fixture(
        &fixture
            .root
            .join("tools/katana-host-e2e/src/context_menu_input.rs"),
        "use katana_language_editor_egui::EguiLanguageEditor;\n",
    )?;
    let result = ContextMenuContractAudit::validate_actual_input_contract_at(
        &ContextMenuContractEntries::leaves(),
        &fixture.root,
    );
    assert_rejected(result, "actual KLE editor")
}

#[test]
fn rejects_host_e2e_scope_without_three_routes() -> Result<(), String> {
    let fixture = HostE2eFixture::new()?;
    let source = host_test_source().replace(
        "assert_eq!(ContextMenuOpenRoute::ALL.len(), 3)",
        "assert_eq!(ContextMenuOpenRoute::ALL.len(), 2)",
    );
    write_fixture(
        &fixture
            .root
            .join("tools/katana-host-e2e/tests/context_menu_input.rs"),
        &source,
    )?;
    let result = ContextMenuContractAudit::validate_actual_input_contract_at(
        &ContextMenuContractEntries::leaves(),
        &fixture.root,
    );
    assert_rejected(result, "all-route cardinality")
}

#[test]
fn rejects_source_only_markers_in_comments_and_strings() -> Result<(), String> {
    let fixture = HostE2eFixture::new()?;
    let source = host_test_source()
        .replace("FixedSourceHarnessBuilder", "// FixedSourceHarnessBuilder")
        .replace("KatanaApp", "\"KatanaApp\"")
        .replace(
            "ContextMenuSourceInventory::case_specs()",
            "\"ContextMenuSourceInventory::case_specs()\"",
        );
    write_fixture(
        &fixture
            .root
            .join("tools/katana-host-e2e/tests/context_menu_input.rs"),
        &source,
    )?;
    let result = ContextMenuContractAudit::validate_actual_input_contract_at(
        &ContextMenuContractEntries::leaves(),
        &fixture.root,
    );
    assert_rejected(result, "fixed source harness")
}

#[test]
fn rejects_direct_katana_action_injection() -> Result<(), String> {
    for (marker, message) in [
        ("AppAction::Save;", "direct AppAction injection"),
        ("pending_action = Some(action);", "pending action injection"),
        ("trigger_action(action);", "trigger_action injection"),
    ] {
        let fixture = HostE2eFixture::new()?;
        let source = host_test_source().replace(
            "fn physical_context_menu_input_emits",
            &format!("{marker}\nfn physical_context_menu_input_emits"),
        );
        write_fixture(
            &fixture
                .root
                .join("tools/katana-host-e2e/tests/context_menu_input.rs"),
            &source,
        )?;
        let result = ContextMenuContractAudit::validate_actual_input_contract_at(
            &ContextMenuContractEntries::leaves(),
            &fixture.root,
        );
        assert_rejected(result, message)?;
    }
    Ok(())
}

#[test]
fn rejects_direct_state_setup_and_fixed_sleep() -> Result<(), String> {
    for (marker, message) in [
        ("app_state_mut();", "mutable KatanA state setup"),
        ("Document::new();", "direct document setup"),
        (
            "open_documents.push(document);",
            "direct document list setup",
        ),
        ("active_doc_idx = Some(0);", "direct active document setup"),
        ("thread::sleep();", "fixed sleep"),
    ] {
        let fixture = HostE2eFixture::new()?;
        let source = host_runtime_source().replace(
            "fn run_public_kle_route()",
            &format!("{marker}\nfn run_public_kle_route()"),
        );
        write_fixture(
            &fixture
                .root
                .join("tools/katana-host-e2e/src/context_menu_input.rs"),
            &source,
        )?;
        let result = ContextMenuContractAudit::validate_actual_input_contract_at(
            &ContextMenuContractEntries::leaves(),
            &fixture.root,
        );
        assert_rejected(result, message)?;
    }
    Ok(())
}

#[test]
fn rejects_kle_owned_bypass_and_simulator_counter() -> Result<(), String> {
    for (marker, message) in [
        ("coordinate_map();", "KLE coordinate map"),
        ("semantic_action_map();", "KLE semantic action map"),
        ("kle_raw_input();", "KLE raw-input construction"),
        ("build_kle_raw_input();", "KLE raw-input construction"),
        ("simulator_counter += 1;", "simulator counter"),
        ("effect_counter += 1;", "test-only effect counter"),
    ] {
        let fixture = HostE2eFixture::new()?;
        let source = host_test_source().replace(
            "fn physical_context_menu_input_emits",
            &format!("{marker}\nfn physical_context_menu_input_emits"),
        );
        write_fixture(
            &fixture
                .root
                .join("tools/katana-host-e2e/tests/context_menu_input.rs"),
            &source,
        )?;
        let result = ContextMenuContractAudit::validate_actual_input_contract_at(
            &ContextMenuContractEntries::leaves(),
            &fixture.root,
        );
        assert_rejected(result, message)?;
    }
    Ok(())
}

#[test]
fn rejects_justfile_without_host_e2e_prerequisite() -> Result<(), String> {
    let fixture = HostE2eFixture::new()?;
    write_fixture(
        &fixture.root.join("Justfile"),
        "katana-host-e2e-context-menu:\n    cargo test --manifest-path tools/katana-host-e2e/Cargo.toml --locked --test context_menu_input\nkatana-parity-check:\n    cargo run\n",
    )?;
    let result = ContextMenuContractAudit::validate_actual_input_contract_at(
        &ContextMenuContractEntries::leaves(),
        &fixture.root,
    );
    assert_rejected(result, "must run ContextMenu host E2E")
}
