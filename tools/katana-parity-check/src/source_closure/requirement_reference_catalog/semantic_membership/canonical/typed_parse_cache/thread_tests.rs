use super::super::super::ValidationContext;
use super::super::{Arc, MAX_KEY, POISONED, TypedAnchor, TypedParseCache, typed_context};
use super::{SOURCE, canonical};
use std::{sync::Barrier, thread};

const WORKERS: usize = 4;
type ParseWorker = thread::JoinHandle<Result<Arc<[TypedAnchor]>, String>>;

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn same_context_parallel_miss_and_hit_keep_owned_oracle_values() -> Result<(), String> {
    assert_send_sync::<ValidationContext>();
    assert_send_sync::<Arc<[TypedAnchor]>>();
    let context = Arc::new(ValidationContext::new()?);
    let barrier = Arc::new(Barrier::new(WORKERS));
    let oracle = canonical(&typed_context::collect(SOURCE)?)?;
    let mut workers = Vec::new();
    for _ in 0..WORKERS {
        let context = Arc::clone(&context);
        let barrier = Arc::clone(&barrier);
        workers.push(thread::spawn(
            move || -> Result<Arc<[TypedAnchor]>, String> {
                barrier.wait();
                let miss = context.typed_anchors(SOURCE)?;
                let hit = context.typed_anchors(SOURCE)?;
                assert!(Arc::ptr_eq(&miss, &hit));
                Ok(hit)
            },
        ));
    }
    let shared = join_workers(workers, &oracle)?;
    assert!(Arc::ptr_eq(&shared, &context.typed_anchors(SOURCE)?));
    assert_eq!(context.decode_count(), 1);
    Ok(())
}

fn join_workers(workers: Vec<ParseWorker>, oracle: &[u8]) -> Result<Arc<[TypedAnchor]>, String> {
    let mut first = None;
    for worker in workers {
        let result = worker.join().map_err(|_| "parse worker panicked")??;
        assert_eq!(canonical(&result)?, oracle);
        if let Some(first) = &first {
            assert!(Arc::ptr_eq(first, &result));
        } else {
            first = Some(result);
        }
    }
    first.ok_or_else(|| "no workers".to_owned())
}

#[test]
fn context_poison_is_explicit_for_cached_invalid_and_oversized_input() -> Result<(), String> {
    let context = Arc::new(ValidationContext::new()?);
    let baseline = context.typed_anchors(SOURCE)?;
    assert!(!baseline.is_empty());
    let poison = Arc::clone(&context);
    let worker = thread::spawn(move || -> Result<(), String> {
        let _guard = poison.typed_parse_cache.lock().map_err(|e| e.to_string())?;
        std::panic::resume_unwind(Box::new("intentional cache poison"));
    });
    assert!(worker.join().is_err());
    let oversized = format!("//{}", "x".repeat(MAX_KEY));
    for source in [SOURCE, "fn {", oversized.as_str()] {
        assert_eq!(
            context.typed_anchors(source).err().as_deref(),
            Some(POISONED)
        );
    }
    Ok(())
}

#[test]
fn new_context_has_no_entries_from_previous_operation() -> Result<(), String> {
    let first = ValidationContext::new()?;
    let retained = first.typed_anchors(SOURCE)?;
    assert_eq!(first.decode_count(), 1);
    drop(first);
    let next = ValidationContext::new()?;
    assert!(TypedParseCache::lookup(&next.typed_parse_cache, SOURCE)?.is_none());
    let new_value = next.typed_anchors(SOURCE)?;
    assert!(!Arc::ptr_eq(&retained, &new_value));
    assert_eq!(canonical(&retained)?, canonical(&new_value)?);
    assert_eq!(next.decode_count(), 1);
    Ok(())
}
