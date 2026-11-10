use super::{TestResult, edit, explicit_text, history, with_fs};
use crate::text_document_registry::{RecordContent, TextDocumentRegistry};
use crate::{
    Activation, FunctionalEditorHost, HostError, StorageError, TextTabGroup, TextTabGroups,
};
use katana_language_editor::editing::ByteSelection;
use std::{fs, path::Path, path::PathBuf, rc::Rc};

mod capture;
mod captured_host;
mod close;
mod fixture;
mod legacy;
mod operations;
mod raw;
mod recovery;
mod restore;
mod snapshot;
mod storage;

use capture::Capture;
use fixture::{Fixture, group, roundtrip};
