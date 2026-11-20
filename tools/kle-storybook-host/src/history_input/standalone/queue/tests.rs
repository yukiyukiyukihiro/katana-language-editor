use super::{Disposition, EventBatch, ProjectionDelivery, Queue, Rc, Registration};
use crate::{FunctionalEditorHost, HostError};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn delivery() -> Result<ProjectionDelivery, HostError> {
    let host = FunctionalEditorHost::new()?;
    let delivery = host.shared().borrow().search_navigation.delivery_view();
    Ok(delivery)
}

#[test]
fn standalone_queue_duplicate_poison_is_not_a_delivered_idle() -> TestResult {
    let registration = Registration::default();
    let queue = registration.begin()?;
    let first = Queue::effect(Rc::downgrade(&queue), EventBatch::empty(), delivery()?);
    let duplicate = Queue::effect(Rc::downgrade(&queue), EventBatch::empty(), delivery()?);
    queue.arm()?;
    assert!(first.consume_once().is_ok());
    assert!(duplicate.consume_once().is_err());
    assert!(matches!(
        queue.claim(),
        Err(HostError::InvalidHistoryObservation)
    ));
    Ok(())
}

#[test]
fn standalone_queue_requires_armed_delivery_and_weak_handler_does_not_keep_registration()
-> TestResult {
    let registration = Registration::default();
    let queue = registration.begin()?;
    let late = Queue::effect(Rc::downgrade(&queue), EventBatch::empty(), delivery()?);
    drop(queue);
    let queue = registration.begin()?;
    assert!(late.consume_once().is_err());
    let current = Queue::effect(Rc::downgrade(&queue), EventBatch::empty(), delivery()?);
    queue.arm()?;
    assert!(current.consume_once().is_ok());
    assert!(matches!(queue.claim(), Ok(Disposition::Idle)));
    assert!(queue.claim().is_err());
    Ok(())
}
