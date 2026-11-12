use super::super::carry_forward::MappingState;
use super::*;

#[test]
fn all_ten_sets_every_ordered_record_and_duplicate_row_memberships_are_retained()
-> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let c = captured(&f.binding.semantic_memberships)?;
    let counts = [1, 145, 260, 612, 11027, 11027, 8337, 5, 44831, 23];
    assert_eq!(
        c.retained_baseline
            .sets
            .iter()
            .map(|s| s.count)
            .collect::<Vec<_>>(),
        counts
    );
    assert_eq!(
        c.carry_forward_obligations.len(),
        counts.iter().sum::<usize>()
    );
    let mut ordered_obligations = c.carry_forward_obligations.iter();
    for (set_ordinal, set) in c.retained_baseline.sets.iter().enumerate() {
        for (record_ordinal, record) in set.records.iter().enumerate() {
            let entry = ordered_obligations
                .next()
                .ok_or("ordered obligation absent")?;
            assert_eq!(entry.set_ordinal, set_ordinal);
            assert_eq!(entry.record_ordinal, record_ordinal);
            assert_eq!(entry.pointer, record.pointer);
            assert_eq!(entry.record_sha256, record.record_sha256);
            if matches!(
                entry.mapping_state,
                MappingState::SourceFilePreserved | MappingState::SourceFileEdgesVerified
            ) {
                assert_eq!(entry.set_kind, "source_files");
                assert!(entry.original_reasons.is_empty());
            } else {
                assert!(entry.is_open());
            }
        }
    }
    for subset in &c.retained_baseline.sets[9].records {
        assert!(
            c.retained_baseline.sets[1]
                .records
                .iter()
                .any(|r| r.pointer == subset.pointer && r.record_sha256 == subset.record_sha256)
        );
    }
    for set in [1, 9] {
        let mut changed = f.binding.semantic_memberships.clone();
        let CanonicalMembershipEvidence::Captured { catalog } = &mut changed else {
            return Err("capture missing".into());
        };
        catalog.retained_baseline.sets[set].records.swap(0, 1);
        assert!(validate_embedded(&f.current(), &changed, &context).is_err());
    }
    for kind in [6, 7, 8] {
        let mut changed = f.binding.semantic_memberships.clone();
        let CanonicalMembershipEvidence::Captured { catalog } = &mut changed else {
            return Err("capture missing".into());
        };
        let n = catalog
            .carry_forward_obligations
            .iter()
            .position(|o| o.set_ordinal == kind)
            .ok_or("old obligation absent")?;
        catalog.carry_forward_obligations.remove(n);
        assert!(validate_embedded(&f.current(), &changed, &context).is_err());
    }
    Ok(())
}
