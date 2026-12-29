use super::*;

pub(super) fn assert_fixed_reference_revision_and_cleanliness(root: &Path) -> TestResult {
    assert_fixed_reference_revision(root)?;
    assert_fixed_reference_clean(root)
}

pub(super) fn assert_fixed_reference_revision(root: &Path) -> TestResult {
    let head = crate::system::ProcessService::create_command("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "HEAD"])
        .output()?;
    if !head.status.success() {
        return Err(test_error(format!(
            "git HEAD failed: {}",
            String::from_utf8_lossy(&head.stderr).trim()
        )));
    }
    assert_eq!(
        String::from_utf8(head.stdout)?.trim(),
        FIXED_KATANA_REVISION
    );
    Ok(())
}

pub(super) fn assert_fixed_reference_clean(root: &Path) -> TestResult {
    let status = crate::system::ProcessService::create_command("git")
        .arg("-C")
        .arg(root)
        .args(["status", "--porcelain"])
        .output()?;
    if !status.status.success() {
        return Err(test_error(format!(
            "git status failed: {}",
            String::from_utf8_lossy(&status.stderr).trim()
        )));
    }
    assert!(
        status.stdout.is_empty(),
        "sealed fixed reference checkout must remain clean: {}",
        String::from_utf8_lossy(&status.stdout)
    );
    Ok(())
}

pub(super) fn assert_cached_source_bytes(fixture: &Fixture, root: &Path) -> TestResult {
    for relative in DEFAULT_TREE_PATHS {
        let cached = fs::read(root.join(relative))?;
        let captured = fs::read(
            fixture
                .root
                .join("input/raw/provenance/katana-tree")
                .join(relative),
        )?;
        assert_eq!(cached, captured, "source bytes differ: {relative}");
    }
    Ok(())
}

pub(super) fn update_tree_fingerprint(value: &mut serde_json::Value) -> TestResult {
    let mut records = option_result(
        value["root"]["evidence"]["katana_tree"].as_array(),
        "tree evidence missing",
    )?
    .iter()
    .map(|entry| {
        Ok(format!(
            "{}\0{}\n",
            option_result(entry["source_path"].as_str(), "source path missing")?,
            option_result(entry["sha256"].as_str(), "source SHA missing")?
        ))
    })
    .collect::<TestResult<Vec<_>>>()?;
    records.sort_unstable();
    value["root"]["katana_tree_fingerprint"] =
        serde_json::json!(sha256_hex(records.concat().as_bytes()));
    Ok(())
}
