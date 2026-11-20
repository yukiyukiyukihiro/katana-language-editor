use super::super::{
    Arc, MAX_ENTRIES, MAX_ENTRY, MAX_KEY, MAX_PAYLOAD, Mutex, PreparedEntry, TypedAnchor,
    TypedParseCache, size, typed_context,
};
use super::{SOURCE, canonical, equivalent};

fn comment(bytes: usize) -> String {
    let mut source = String::from("//");
    source.push_str(&"x".repeat(bytes - source.len()));
    source
}

fn sized_facts(key: &str, charge: usize) -> Result<Arc<[TypedAnchor]>, String> {
    let mut facts = typed_context::collect(SOURCE)?;
    let first = facts.first_mut().ok_or("missing positive anchor")?;
    first.relation = String::new();
    let base = size::entry(key.len(), &facts).ok_or("fixture charge overflow")?;
    let extra = charge.checked_sub(base).ok_or("fixture charge too small")?;
    facts.first_mut().ok_or("missing anchor")?.relation = String::with_capacity(extra);
    assert_eq!(size::entry(key.len(), &facts), Some(charge));
    Ok(facts.into())
}

#[test]
fn key_limit_and_larger_valid_input_do_not_reject_input() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    equivalent(&cache, SOURCE)?;
    let at_limit = comment(MAX_KEY);
    let above = comment(MAX_KEY + 1);
    assert_ne!(at_limit, above);
    assert!(typed_context::collect(&above)?.is_empty());
    let retained = TypedParseCache::collect(&cache, &at_limit)?;
    assert!(Arc::ptr_eq(
        &retained,
        &TypedParseCache::collect(&cache, &at_limit)?
    ));
    equivalent(&cache, &above)?;
    let state = cache.lock().map_err(|e| e.to_string())?;
    assert!(state.entries.contains_key(at_limit.as_str()));
    assert!(!state.entries.contains_key(above.as_str()));
    Ok(())
}

#[test]
fn entry_charge_inclusive_limit_and_overflow_are_non_admission() -> Result<(), String> {
    let at_limit = sized_facts(SOURCE, MAX_ENTRY)?;
    assert!(PreparedEntry::new(SOURCE, &at_limit).is_some());
    let above = sized_facts(SOURCE, MAX_ENTRY + 1)?;
    assert!(PreparedEntry::new(SOURCE, &above).is_none());
    assert_eq!(size::entry(usize::MAX, &at_limit), None);
    let cache = Mutex::new(TypedParseCache::default());
    let returned = TypedParseCache::publish(&cache, SOURCE, Arc::clone(&above), None)?;
    assert!(Arc::ptr_eq(&above, &returned));
    assert!(cache.lock().map_err(|e| e.to_string())?.entries.is_empty());
    Ok(())
}

#[test]
fn count_limit_keeps_first_entries_and_parses_unretained_sources() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    let first = TypedParseCache::collect(&cache, SOURCE)?;
    for ordinal in 1..MAX_ENTRIES {
        let source = format!("fn item_{ordinal}() {{}}");
        equivalent(&cache, &source)?;
    }
    let extra = "fn overflow_entry() {}";
    equivalent(&cache, extra)?;
    equivalent(&cache, "fn {")?;
    assert!(Arc::ptr_eq(
        &first,
        &TypedParseCache::collect(&cache, SOURCE)?
    ));
    let state = cache.lock().map_err(|e| e.to_string())?;
    assert_eq!(state.entries.len(), MAX_ENTRIES);
    assert!(!state.entries.contains_key(extra));
    assert!(!state.entries.contains_key("fn {"));
    Ok(())
}

#[test]
fn payload_limit_is_inclusive_first_fill_and_never_evicts() -> Result<(), String> {
    let key = "fn f000() {}";
    let facts = sized_facts(key, MAX_ENTRY)?;
    let mut state = TypedParseCache::default();
    let slots = MAX_PAYLOAD / MAX_ENTRY;
    for ordinal in 0..slots {
        let source = format!("fn f{ordinal:03}() {{}}");
        let prepared = PreparedEntry::new(&source, &facts).ok_or("fixture not admitted")?;
        state.retain(prepared, &facts);
    }
    assert_eq!(state.payload, MAX_PAYLOAD);
    assert_eq!(state.entries.len(), slots);
    let cache = Mutex::new(state);
    equivalent(&cache, SOURCE)?;
    let hit = TypedParseCache::lookup(&cache, key)?.ok_or("first entry evicted")?;
    assert!(Arc::ptr_eq(&hit, &facts));
    assert!(
        !cache
            .lock()
            .map_err(|e| e.to_string())?
            .entries
            .contains_key(SOURCE)
    );
    Ok(())
}

#[test]
fn admission_checked_add_overflow_does_not_wrap() -> Result<(), String> {
    let facts: Arc<[TypedAnchor]> = typed_context::collect(SOURCE)?.into();
    assert!(!facts.is_empty());
    let prepared = PreparedEntry::new(SOURCE, &facts).ok_or("positive not admitted")?;
    let mut state = TypedParseCache {
        payload: usize::MAX,
        ..TypedParseCache::default()
    };
    state.retain(prepared, &facts);
    assert!(state.entries.is_empty());
    assert_eq!(state.payload, usize::MAX);
    assert_eq!(
        canonical(&facts)?,
        canonical(&typed_context::collect(SOURCE)?)?
    );
    Ok(())
}

#[test]
fn oversized_successful_dto_returns_oracle_without_retention() -> Result<(), String> {
    const ANCHORS: usize = 64;
    const REPEATED_CALLS: usize = 2;
    let mut source = format!("mod outer {{ /*{}*/\n", "x".repeat(MAX_ENTRY / ANCHORS));
    for ordinal in 0..ANCHORS {
        source.push_str(&format!("fn member_{ordinal}() {{}}\n"));
    }
    source.push('}');
    assert!(source.len() < MAX_KEY);
    let oracle = typed_context::collect(&source)?;
    assert!(!oracle.is_empty());
    assert!(size::entry(source.len(), &oracle).ok_or("charge overflow")? > MAX_ENTRY);
    let expected = canonical(&oracle)?;
    drop(oracle);
    let cache = Mutex::new(TypedParseCache::default());
    equivalent(&cache, SOURCE)?;
    for _ in 0..REPEATED_CALLS {
        let facts = TypedParseCache::collect(&cache, &source)?;
        assert_eq!(canonical(&facts)?, expected);
        assert!(
            !cache
                .lock()
                .map_err(|e| e.to_string())?
                .entries
                .contains_key(source.as_str())
        );
    }
    Ok(())
}
