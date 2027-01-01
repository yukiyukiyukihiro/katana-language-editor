use super::super::super::identity;
use super::{Arc, Mutex, TypedAnchor, TypedParseCache, typed_context};

#[path = "boundary_tests.rs"]
mod boundary;
#[path = "thread_tests.rs"]
mod threads;

pub(super) const SOURCE: &str = "fn original() { let value = 1; }\n";
pub(super) const RICH: &str = r#"
#![doc = "typed parse fixture"]
mod nested {
    pub struct Holder<T>(T);
    pub trait Inspect<T> { fn inspect(&self) -> &T; }
    impl<T: Clone> Inspect<T> for Holder<T> where T: Send {
        fn inspect(&self) -> &T { &self.0 }
    }
    impl<T> Holder<T> {
        fn collect(&self) { let _ = vec![1, 2]; let _ = vec![0; 2]; }
    }
    enum Choice { First, Second }
    #[test] fn nested_test() { let _ = "かな"; }
}
"#;

pub(super) fn canonical(facts: &[TypedAnchor]) -> Result<Vec<u8>, String> {
    identity::canonical(&facts)
}

pub(super) fn equivalent(cache: &Mutex<TypedParseCache>, source: &str) -> Result<(), String> {
    match typed_context::collect(source) {
        Ok(oracle) => {
            let cold = TypedParseCache::collect(cache, source)?;
            let warm = TypedParseCache::collect(cache, source)?;
            assert_eq!(canonical(&oracle)?, canonical(&cold)?);
            assert_eq!(canonical(&oracle)?, canonical(&warm)?);
        }
        Err(expected) => {
            assert_eq!(
                TypedParseCache::collect(cache, source).err(),
                Some(expected.clone())
            );
            assert_eq!(
                TypedParseCache::collect(cache, source).err(),
                Some(expected)
            );
        }
    }
    Ok(())
}

#[test]
fn cold_warm_and_new_operation_equal_uncached_oracle() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    assert!(!typed_context::collect(SOURCE)?.is_empty());
    assert!(!typed_context::collect(RICH)?.is_empty());
    for source in [SOURCE, RICH] {
        equivalent(&cache, source)?;
        let first = TypedParseCache::collect(&cache, source)?;
        let hit = TypedParseCache::collect(&cache, source)?;
        assert!(Arc::ptr_eq(&first, &hit));
        let fresh = Mutex::new(TypedParseCache::default());
        let separate = TypedParseCache::collect(&fresh, source)?;
        assert!(!Arc::ptr_eq(&first, &separate));
        assert_eq!(canonical(&first)?, canonical(&separate)?);
    }
    Ok(())
}

#[test]
fn exact_bytes_original_one_byte_original_do_not_alias() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    let changed = SOURCE.replacen("1", "2", 1);
    assert_eq!(SOURCE.len(), changed.len());
    assert_ne!(SOURCE.as_bytes(), changed.as_bytes());
    let original = TypedParseCache::collect(&cache, SOURCE)?;
    let mutation = TypedParseCache::collect(&cache, &changed)?;
    assert_ne!(canonical(&original)?, canonical(&mutation)?);
    assert!(!Arc::ptr_eq(&original, &mutation));
    let restored = TypedParseCache::collect(&cache, SOURCE)?;
    assert!(Arc::ptr_eq(&original, &restored));
    assert_eq!(
        canonical(&typed_context::collect(&changed)?)?,
        canonical(&mutation)?
    );
    Ok(())
}

#[test]
fn text_forms_and_empty_results_keep_oracle_bytes_or_error() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    equivalent(&cache, SOURCE)?;
    for source in [
        "",
        "\n",
        "// comment\n",
        "fn unicode() { let _ = \"かなé\"; }",
        "fn crlf() {\r\n}\r\n",
        "\u{feff}fn bom() {}\n",
        "#!/bin/rust\nfn script() {}\n",
        "impl !Send for Thing {}",
        "fn macros() { opaque!(a => b); }",
    ] {
        equivalent(&cache, source)?;
    }
    let empty = TypedParseCache::collect(&cache, "")?;
    assert!(empty.is_empty());
    assert!(Arc::ptr_eq(&empty, &TypedParseCache::collect(&cache, "")?));
    Ok(())
}

#[test]
fn repeated_errors_are_not_retained_or_changed() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    equivalent(&cache, SOURCE)?;
    let entries = cache.lock().map_err(|e| e.to_string())?.entries.len();
    for invalid in ["fn {", "\0", "mod missing {"] {
        assert!(typed_context::collect(invalid).is_err());
        equivalent(&cache, invalid)?;
        assert_eq!(
            cache.lock().map_err(|e| e.to_string())?.entries.len(),
            entries
        );
    }
    Ok(())
}

#[test]
fn semantically_empty_but_distinct_bytes_are_separate_keys() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    let sources = ["", " ", "\n", "\r\n", "//がな", "//か\u{3099}な"];
    for source in sources {
        assert!(typed_context::collect(source)?.is_empty());
        equivalent(&cache, source)?;
        assert!(
            cache
                .lock()
                .map_err(|e| e.to_string())?
                .entries
                .contains_key(source)
        );
    }
    let state = cache.lock().map_err(|e| e.to_string())?;
    assert_eq!(state.entries.len(), sources.len());
    Ok(())
}

#[test]
fn peer_publication_reuses_first_arc_without_double_charging() -> Result<(), String> {
    let cache = Mutex::new(TypedParseCache::default());
    let original = TypedParseCache::collect(&cache, SOURCE)?;
    let peer: Arc<[TypedAnchor]> = typed_context::collect(SOURCE)?.into();
    assert_eq!(canonical(&original)?, canonical(&peer)?);
    assert!(!Arc::ptr_eq(&original, &peer));
    let payload = cache.lock().map_err(|e| e.to_string())?.payload;
    let prepared = super::PreparedEntry::new(SOURCE, &peer);
    let published = TypedParseCache::publish(&cache, SOURCE, peer, prepared)?;
    assert!(Arc::ptr_eq(&original, &published));
    let state = cache.lock().map_err(|e| e.to_string())?;
    assert_eq!(state.payload, payload);
    assert_eq!(state.entries.len(), 1);
    Ok(())
}
