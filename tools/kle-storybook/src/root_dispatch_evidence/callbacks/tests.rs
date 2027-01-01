use super::{CLASSES, CallbackTrace, Class, Record};

fn trace() -> CallbackTrace {
    let mut trace = CallbackTrace::default();
    for class in CLASSES {
        trace.record(class, 0);
    }
    trace
}

fn declared() -> Vec<Record> {
    CLASSES
        .into_iter()
        .rev()
        .filter(|class| *class != Class::GlobalAction)
        .map(|class| (class, 0))
        .collect()
}

#[test]
fn empty_global_callback_is_observed_even_when_receipt_omits_its_class() {
    let declared = declared();
    assert_eq!(trace().reconcile(&declared).ok(), Some(declared));
}

#[test]
fn nonzero_counts_are_reconciled_by_class_not_callback_order() {
    let mut trace = trace();
    for (class, count) in &mut trace.records {
        *count = usize::from(*class == Class::GlobalAction || *class == Class::Text);
    }
    let declared: Vec<_> = trace.records.iter().rev().copied().collect();
    assert_eq!(trace.reconcile(&declared).ok(), Some(declared));
}

#[test]
fn every_missing_callback_is_rejected_including_empty_global() {
    for missing in CLASSES {
        let mut trace = trace();
        trace.records.retain(|(class, _)| *class != missing);
        assert!(trace.reconcile(&declared()).is_err());
    }
}

#[test]
fn every_duplicate_callback_is_rejected() {
    for repeated in CLASSES {
        let mut trace = trace();
        trace.record(repeated, 0);
        assert!(trace.reconcile(&declared()).is_err());
    }
}

#[test]
fn every_declared_count_mismatch_is_rejected() {
    for wrong in CLASSES {
        let trace = trace();
        let mut declared = trace.records.clone();
        for (class, count) in &mut declared {
            if *class == wrong {
                *count = 1;
            }
        }
        assert!(trace.reconcile(&declared).is_err());
    }
}

#[test]
fn duplicate_or_missing_declarations_are_rejected() {
    for class in declared().into_iter().map(|(class, _)| class) {
        let mut duplicate = declared();
        duplicate.push((class, 0));
        assert!(trace().reconcile(&duplicate).is_err());
        let mut missing = declared();
        missing.retain(|(actual, _)| *actual != class);
        assert!(trace().reconcile(&missing).is_err());
    }
}

#[test]
fn omitted_global_declaration_cannot_hide_a_nonzero_callback() {
    let mut trace = trace();
    for (class, count) in &mut trace.records {
        if *class == Class::GlobalAction {
            *count = 1;
        }
    }
    assert!(trace.reconcile(&declared()).is_err());
}

#[test]
fn clear_revokes_all_previous_observations() {
    let mut trace = trace();
    assert!(trace.reconcile(&declared()).is_ok());
    trace.clear();
    assert!(trace.records.is_empty());
    assert!(trace.reconcile(&declared()).is_err());
}
