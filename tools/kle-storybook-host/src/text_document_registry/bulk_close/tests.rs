use super::super::Record;
use super::{TestResult, TextDocumentRegistry, edit, history, same_host, with_fs, write};

#[path = "boundaries.rs"]
mod boundaries;
#[path = "disk.rs"]
mod disk;
#[path = "history.rs"]
mod history_checks;
#[path = "identity.rs"]
mod identity;
#[cfg(unix)]
#[path = "identity_unix.rs"]
mod identity_unix;
#[path = "matrix.rs"]
mod matrix;
#[path = "matrix_active.rs"]
mod matrix_active;
#[path = "pin.rs"]
mod pin;
#[path = "queue.rs"]
mod queue;
#[path = "support.rs"]
mod support;
