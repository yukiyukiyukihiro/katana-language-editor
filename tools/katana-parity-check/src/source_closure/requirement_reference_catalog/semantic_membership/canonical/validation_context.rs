use super::super::{fixed_baseline, retention};
use super::{branch_anchors, carry_forward, identity, requirement_anchors::BaselineRequirements};
use crate::source_closure::source_anchor::typed_context::TypedAnchor;
use serde_json::Value;
use std::sync::{Arc, Mutex};

#[path = "typed_parse_cache.rs"]
mod typed_parse_cache;
use typed_parse_cache::TypedParseCache;

pub(in crate::source_closure) struct ValidationContext {
    pub(super) baseline: retention::Baseline,
    pub(super) baseline_source_anchors: branch_anchors::BaselineAnchors,
    pub(super) baseline_requirements: BaselineRequirements,
    pub(super) retained_reasons: Vec<Vec<Vec<carry_forward::RetainedReason>>>,
    typed_parse_cache: Mutex<TypedParseCache>,
    #[cfg(test)]
    decode_count: usize,
}

impl ValidationContext {
    pub(in crate::source_closure) fn new() -> Result<Self, String> {
        #[cfg(test)]
        OBSERVED_DECODES.with(|n| n.set(n.get() + 1));
        let raw = fixed_baseline::baseline()?;
        let value = retention::authenticate(&raw)?;
        let baseline = retention::build_authenticated(
            &value,
            &crate::source_closure::fingerprint::sha256_hex(&raw),
        )?;
        let baseline_source_anchors = branch_anchors::baseline(&value)?;
        let baseline_requirements = BaselineRequirements::from_retained(&value)?;
        let retained_reasons = reasons(&baseline, &value)?;
        /* WHY: 大きなraw/Valueをcontextにもpayloadにも保持しない。 */
        Ok(Self {
            baseline,
            baseline_source_anchors,
            baseline_requirements,
            retained_reasons,
            typed_parse_cache: Mutex::new(TypedParseCache::default()),
            #[cfg(test)]
            decode_count: 1,
        })
    }

    pub(super) fn validate_baseline(&self, baseline: &retention::Baseline) -> Result<(), String> {
        identity::same("all ten ordered baseline sets", &self.baseline, baseline)
    }

    pub(super) fn typed_anchors(&self, source: &str) -> Result<Arc<[TypedAnchor]>, String> {
        TypedParseCache::collect(&self.typed_parse_cache, source)
    }

    #[cfg(test)]
    pub(super) fn decode_count(&self) -> usize {
        self.decode_count
    }
}

fn reasons(
    baseline: &retention::Baseline,
    value: &Value,
) -> Result<Vec<Vec<Vec<carry_forward::RetainedReason>>>, String> {
    baseline
        .sets
        .iter()
        .enumerate()
        .map(|(set, retained)| {
            retained
                .records
                .iter()
                .map(|record| {
                    let original = value
                        .pointer(&record.pointer)
                        .ok_or("retained reason pointer missing")?;
                    let mut reasons = Vec::new();
                    if set != 0 {
                        carry_forward::collect_reasons(original, "", &mut reasons)?;
                        if matches!(set, 5..=8) && reasons.is_empty() {
                            reasons.push(carry_forward::RetainedReason {
                                pointer: String::new(),
                                canonical_value: String::from_utf8(identity::canonical(original)?)
                                    .map_err(|error| error.to_string())?,
                            });
                        }
                    }
                    Ok(reasons)
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
thread_local! { static OBSERVED_DECODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

#[cfg(test)]
pub(super) fn observed_decodes() -> usize {
    OBSERVED_DECODES.with(std::cell::Cell::get)
}
