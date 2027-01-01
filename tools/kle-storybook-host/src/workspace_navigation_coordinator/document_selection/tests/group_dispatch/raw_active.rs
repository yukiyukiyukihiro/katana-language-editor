use super::{
    BFixture, DocumentSelectionOutcome, TestResult, capture::Slots, expected, helpers, literals,
    read, saved, six, stages, status, with_fixture,
};
use crate::text_document_registry::direct_selection::fixture::Payload;

mod add;
mod foreground;
mod poll;
mod restore;
mod support;

use support::{Case, json, raw};
