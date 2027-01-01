use crate::source_closure::source_anchor::typed_context::{self, TypedAnchor};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[path = "typed_parse_cache/size.rs"]
mod size;

const MAX_ENTRIES: usize = 256;
const MAX_PAYLOAD: usize = 64 * 1024 * 1024;
const MAX_ENTRY: usize = 8 * 1024 * 1024;
const MAX_KEY: usize = 1024 * 1024;
const POISONED: &str = "typed parse cache mutex poisoned";

#[derive(Default)]
pub(super) struct TypedParseCache {
    entries: HashMap<Box<str>, Arc<[TypedAnchor]>>,
    payload: usize,
}

struct PreparedEntry {
    key: Box<str>,
    charge: usize,
}

impl PreparedEntry {
    fn new(source: &str, facts: &[TypedAnchor]) -> Option<Self> {
        if source.len() > MAX_KEY {
            return None;
        }
        let charge = size::entry(source.len(), facts)?;
        if charge > MAX_ENTRY {
            return None;
        }
        Some(Self {
            key: Box::from(source),
            charge,
        })
    }
}

impl TypedParseCache {
    pub(super) fn collect(cache: &Mutex<Self>, source: &str) -> Result<Arc<[TypedAnchor]>, String> {
        if let Some(facts) = Self::lookup(cache, source)? {
            return Ok(facts);
        }
        /* WHY: parser/scanと再帰charge計算をMutex guardの外で完了させる。 */
        let facts: Arc<[TypedAnchor]> = typed_context::collect(source)?.into();
        let prepared = PreparedEntry::new(source, &facts);
        Self::publish(cache, source, facts, prepared)
    }

    fn lookup(cache: &Mutex<Self>, source: &str) -> Result<Option<Arc<[TypedAnchor]>>, String> {
        let cache = cache.lock().map_err(|_| POISONED.to_owned())?;
        Ok(cache.entries.get(source).cloned())
    }

    fn publish(
        cache: &Mutex<Self>,
        source: &str,
        facts: Arc<[TypedAnchor]>,
        prepared: Option<PreparedEntry>,
    ) -> Result<Arc<[TypedAnchor]>, String> {
        let mut cache = cache.lock().map_err(|_| POISONED.to_owned())?;
        if let Some(existing) = cache.entries.get(source) {
            return Ok(Arc::clone(existing));
        }
        if let Some(prepared) = prepared {
            cache.retain(prepared, &facts);
        }
        Ok(facts)
    }

    fn retain(&mut self, prepared: PreparedEntry, facts: &Arc<[TypedAnchor]>) {
        let Some(payload) = self.payload.checked_add(prepared.charge) else {
            return;
        };
        if self.entries.len() >= MAX_ENTRIES || payload > MAX_PAYLOAD {
            return;
        }
        self.entries.insert(prepared.key, Arc::clone(facts));
        self.payload = payload;
    }
}

#[cfg(test)]
#[path = "typed_parse_cache/tests.rs"]
mod tests;
