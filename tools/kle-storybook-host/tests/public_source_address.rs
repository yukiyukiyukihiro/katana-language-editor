use egui::{Event, Modifiers, accesskit};
use std::{cell::RefCell, fs, rc::Rc};

#[path = "support/root_transport.rs"]
mod transport;
use transport::RootDispatch;
#[path = "support/source_address.rs"]
mod support;
use support::SourceAddressDriver;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const FIELD: &str = "Source address for the registered file";
const OPEN: &str = "開く";
const ADDRESS: &str = "file:///registered-document.md";
const CONTENT: &str = "# Local document\n\n入力を一度だけ配送する\n";

#[test]
fn public_binding_forwards_one_source_submission_to_a_host_file() -> TestResult {
    assert_source_submission(SourceAddressDriver::open_source_address)
}

#[test]
fn source_field_enter_forwards_one_submission_to_a_host_file() -> TestResult {
    assert_source_submission(|driver, _| {
        driver.frame(vec![Event::Key {
            key: egui::Key::Enter,
            physical_key: Some(egui::Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        }])?;
        Ok(())
    })
}

fn assert_source_submission(
    activate: impl FnOnce(&mut SourceAddressDriver, accesskit::NodeId) -> TestResult,
) -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, CONTENT)?;
    let loaded = Rc::new(RefCell::new(Vec::new()));
    let mut driver = SourceAddressDriver::new(path.clone(), Rc::clone(&loaded))?;
    let submit = driver.type_source_address()?;
    assert!(loaded.borrow().is_empty());
    activate(&mut driver, submit)?;
    driver.frame(Vec::new())?;
    assert_eq!(loaded.borrow().as_slice(), &[CONTENT]);
    assert_eq!(fs::read_to_string(path)?, CONTENT);
    Ok(())
}
