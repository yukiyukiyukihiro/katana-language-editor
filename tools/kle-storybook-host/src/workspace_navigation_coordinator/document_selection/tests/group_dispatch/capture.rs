use super::{BFixture, HostCapture, TestResult};
use crate::text_document_registry::direct_selection::fixture::{Layout, Payload, Records};

pub(super) struct Slots {
    layout: Layout,
    hosts: Vec<Option<HostCapture>>,
}

impl Slots {
    pub fn recent_unchanged(&self, f: &BFixture) {
        let now = Records::capture(&f.nav.registry);
        assert_eq!(now.recent.len(), self.layout.recent.len());
        for (i, (path, pin)) in self.layout.recent.iter().enumerate() {
            assert_eq!(now.recent[i].0.as_os_str(), path.as_os_str());
            assert_eq!(now.recent[i].1, *pin);
        }
    }

    pub fn new(f: &BFixture) -> Self {
        let layout = Records::capture(&f.nav.registry);
        let hosts = layout
            .slots
            .iter()
            .map(|slot| match &slot.payload {
                Payload::Unloaded => None,
                Payload::Text(host) => Some(HostCapture::new(host)),
            })
            .collect();
        Self { layout, hosts }
    }

    pub fn check(
        &self,
        f: &BFixture,
        order: &[usize],
        pins: &[bool],
        replaced: Option<usize>,
    ) -> TestResult {
        let now = Records::capture(&f.nav.registry);
        assert_eq!(now.slots.len(), order.len());
        self.prefix(f, &now, order, pins, replaced)
    }

    pub fn check_appended(
        &self,
        f: &BFixture,
        order: &[usize],
        pins: &[bool],
        path: &std::path::Path,
    ) -> TestResult {
        let now = Records::capture(&f.nav.registry);
        assert_eq!(now.slots.len(), order.len() + 1);
        assert_eq!(order.len(), self.layout.slots.len());
        self.prefix(f, &now, order, pins, None)?;
        let appended = now.slots.get(order.len()).ok_or("appended slot")?;
        assert_eq!(appended.path.as_os_str(), path.as_os_str());
        assert!(!appended.pinned);
        assert!(matches!(&appended.payload, Payload::Unloaded));
        Ok(())
    }

    fn prefix(
        &self,
        f: &BFixture,
        now: &Layout,
        order: &[usize],
        pins: &[bool],
        replaced: Option<usize>,
    ) -> TestResult {
        assert_eq!(order.len(), pins.len());
        assert_eq!(self.hosts.len(), self.layout.slots.len());
        for (position, source) in order.iter().copied().enumerate() {
            let actual = now.slots.get(position).ok_or("current registry slot")?;
            let original = self.layout.slots.get(source).ok_or("original slot")?;
            assert_eq!(actual.path.as_os_str(), original.path.as_os_str());
            assert_eq!(actual.pinned, pins[position]);
            if replaced == Some(source) {
                assert!(matches!(&original.payload, Payload::Unloaded));
                assert!(matches!(&actual.payload, Payload::Text(_host)));
                super::materialized::check(f, position, None)?;
            } else {
                self.payload(source, &actual.payload)?;
            }
        }
        Ok(())
    }

    fn payload(&self, source: usize, actual: &Payload) -> TestResult {
        match (&self.hosts[source], actual) {
            (Some(expected), Payload::Text(host)) => expected.unchanged(host),
            (None, Payload::Unloaded) => Ok(()),
            (Some(_expected), Payload::Unloaded) => Err("Text lost".into()),
            (None, Payload::Text(_host)) => Err("unexpected materialization".into()),
        }
    }
}
