use super::{EXPECTED_COMMIT, invalid};
use eframe::egui::{Event, ImeEvent, RawInput, ViewportId};
use serde::Serialize;
use std::io;

const MAX_RECORDED_BATCHES: usize = 128;
const MAX_EVENTS_PER_BATCH: usize = 128;
const MAX_PREEDIT_BYTES: usize = 1024;

#[derive(Default, Serialize)]
pub(super) struct InputTranscript {
    batches: Vec<FrameBatch>,
    committed: String,
    saw_preedit: bool,
}

#[derive(Serialize)]
struct FrameBatch {
    frame: u64,
    events: Vec<ObservedInput>,
}

pub(super) struct ObservedBatch {
    focused: bool,
    events: Vec<ObservedInput>,
}

#[derive(Serialize)]
#[serde(tag = "type", content = "text", rename_all = "snake_case")]
enum ObservedInput {
    Preedit(String),
    Commit(String),
    AlternateTextPath,
}

impl ObservedBatch {
    pub(super) fn from_raw(input: &RawInput) -> Option<Self> {
        if input.viewport_id != ViewportId::ROOT {
            return None;
        }
        let events = input
            .events
            .iter()
            .filter_map(ObservedInput::from_event)
            .collect::<Vec<_>>();
        (!events.is_empty()).then_some(Self {
            focused: input.focused,
            events,
        })
    }
}

impl ObservedInput {
    fn from_event(event: &Event) -> Option<Self> {
        match event {
            Event::Ime(ImeEvent::Preedit { text, .. }) if !text.is_empty() => {
                Some(Self::Preedit(text.clone()))
            }
            Event::Ime(ImeEvent::Commit(text)) if !text.is_empty() => {
                Some(Self::Commit(text.clone()))
            }
            Event::Text(_) | Event::Paste(_) | Event::Cut => Some(Self::AlternateTextPath),
            _ => None,
        }
    }
}

impl InputTranscript {
    pub(super) fn record(&mut self, frame: u64, batch: ObservedBatch) -> io::Result<bool> {
        if batch.events.is_empty() {
            return Ok(false);
        }
        if !batch.focused || self.batches.last().is_some_and(|last| last.frame >= frame) {
            return Err(invalid(
                "native IME evidence requires focused, ordered root frames",
            ));
        }
        if self.batches.len() >= MAX_RECORDED_BATCHES || batch.events.len() > MAX_EVENTS_PER_BATCH {
            return Err(invalid("native IME transcript exceeded the fixture bound"));
        }
        for event in &batch.events {
            self.record_event(event)?;
        }
        self.batches.push(FrameBatch {
            frame,
            events: batch.events,
        });
        Ok(self.committed == EXPECTED_COMMIT)
    }

    fn record_event(&mut self, event: &ObservedInput) -> io::Result<()> {
        match event {
            ObservedInput::Preedit(text) if text.len() <= MAX_PREEDIT_BYTES => {
                self.saw_preedit = true
            }
            ObservedInput::Commit(text) if self.saw_preedit => {
                let Some(remaining) = EXPECTED_COMMIT.strip_prefix(self.committed.as_str()) else {
                    return Err(invalid("native IME commit did not match the exact fixture"));
                };
                if !remaining.starts_with(text.as_str()) {
                    return Err(invalid("native IME commit did not match the exact fixture"));
                }
                self.committed.push_str(text);
            }
            _ => {
                return Err(invalid(
                    "native fixture requires IME preedit and commit, not text or paste",
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
