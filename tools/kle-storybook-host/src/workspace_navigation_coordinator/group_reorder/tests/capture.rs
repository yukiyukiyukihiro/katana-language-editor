use super::{TestResult, filesystem};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    collections::BTreeSet,
    fmt,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tracing::{
    Event, Subscriber,
    field::{Field, Visit},
};
use tracing_subscriber::{Layer, layer::Context};

const TARGET: &str = "kle_storybook_host::workspace_navigation_coordinator::group_reorder";

#[derive(Debug)]
pub struct Captured {
    target: String,
    level: tracing::Level,
    names: BTreeSet<String>,
    values: Fields,
    disk: Result<Vec<filesystem::FileState>, String>,
}

#[derive(Debug, Default)]
struct Fields {
    metric: Option<String>,
    message: Option<String>,
}

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "metric" {
            self.metric = Some(value.to_owned());
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            self.message = Some(format!("{value:?}"));
        }
    }
}

#[derive(Clone)]
pub struct Capture {
    paths: [PathBuf; 3],
    events: Arc<Mutex<Vec<Captured>>>,
    poisoned: Arc<AtomicBool>,
}

impl Capture {
    pub fn new(paths: [PathBuf; 3]) -> Self {
        Self {
            paths,
            events: Arc::default(),
            poisoned: Arc::default(),
        }
    }

    pub fn assert(&self, count: usize, before: &[filesystem::FileState]) -> TestResult {
        assert!(!self.poisoned.load(Ordering::Relaxed));
        let events = self.events.lock().map_err(|e| e.to_string())?;
        assert_eq!(events.len(), count);
        for event in events.iter() {
            assert_eq!(event.target, TARGET);
            assert_eq!(event.level, tracing::Level::DEBUG);
            assert_eq!(
                event.names,
                BTreeSet::from(["message".into(), "metric".into()])
            );
            assert_eq!(
                event.values.metric.as_deref(),
                Some("diagram_cache_skipped_by_tab_switch")
            );
            assert_eq!(event.values.message.as_deref(), Some("diagram svg cache"));
            assert_eq!(event.disk.as_ref().map_err(String::as_str)?, before);
        }
        Ok(())
    }
}

impl<S: Subscriber> Layer<S> for Capture {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let metadata = event.metadata();
        if metadata.target() != TARGET {
            return;
        }
        let mut values = Fields::default();
        event.record(&mut values);
        let captured = Captured {
            target: metadata.target().into(),
            level: *metadata.level(),
            names: metadata
                .fields()
                .iter()
                .map(|f| f.name().to_owned())
                .collect(),
            values,
            disk: filesystem::observe(&self.paths),
        };
        match self.events.lock() {
            Ok(mut events) => events.push(captured),
            Err(_) => self.poisoned.store(true, Ordering::Relaxed),
        }
    }
}
