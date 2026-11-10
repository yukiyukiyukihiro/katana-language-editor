use super::support::{Fixture as BFixture, TestResult, read, saved, with_fixture};
use super::{expected, host_capture::HostCapture, literals, persistence, preservation};
use crate::{DocumentSelectionOutcome, SelectionIntent};

mod add;
mod aliases;
mod capture;
#[path = "group_dispatch/creation.rs"]
mod creation;
mod errors;
mod fifo;
mod first_failures;
mod groups;
mod helpers;
mod lifecycle;
mod materialized;
mod raw_active;
mod restore;
mod restore_closed_flow;
mod restore_duplicates;
mod restore_new;
mod restore_new_unavailable;
mod restore_unavailable;
mod six;
mod skips;
mod stages;
mod state;
mod status;
mod unsupported;

use helpers::disk;
