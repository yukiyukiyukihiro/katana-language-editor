use super::{TestResult, fixture::Fixture};
use crate::text_document_registry::direct_selection::fixture::Records;

pub(super) const INITIAL: &[(usize, bool, bool)] =
    &[(0, false, true), (1, false, false), (2, false, true)];

/* WHY: 操作後のlayoutから期待値を逆算すると、欠落・並替えの回帰も正解になってしまう。 */
pub(in crate::workspace_owner) struct ExpectedRegistry {
    pub slots: &'static [(usize, bool, bool)],
    pub raw: Option<usize>,
    pub recent: &'static [(usize, bool)],
    pub pending: &'static [usize],
    pub deleted: &'static [usize],
}

impl ExpectedRegistry {
    pub fn initial(raw: Option<usize>) -> Self {
        Self {
            slots: INITIAL,
            raw,
            recent: &[],
            pending: &[],
            deleted: &[],
        }
    }

    pub fn check(&self, f: &Fixture) -> TestResult {
        let layout = Records::capture(f.owner.coordinator.registry_for_owner());
        let expected: Vec<_> = self
            .slots
            .iter()
            .map(|&(i, pinned, loaded)| (f.paths[i].clone(), pinned, loaded))
            .collect();
        let actual: Vec<_> = f
            .owner
            .view()
            .documents
            .into_iter()
            .map(|d| (d.path, d.pinned, d.loaded))
            .collect();
        assert_eq!(actual, expected);
        for &index in self.deleted {
            assert!(!layout.slots.iter().any(|s| s.path == f.paths[index]));
        }
        assert_eq!(layout.active, self.raw);
        self.check_queues(f);
        Ok(())
    }

    fn check_queues(&self, f: &Fixture) {
        let layout = Records::capture(f.owner.coordinator.registry_for_owner());
        assert_eq!(
            layout.recent,
            self.recent
                .iter()
                .map(|&(i, p)| { (f.paths[i].clone(), p) })
                .collect::<Vec<_>>()
        );
        assert_eq!(
            f.owner.view().pending,
            self.pending
                .iter()
                .map(|&i| { f.paths[i].clone() })
                .collect::<Vec<_>>()
        );
    }
}
