use super::{
    TestResult,
    fixture::{A_SLOT, Fixture},
    native_clipboard,
    native_frames::FrameEvidence,
    native_runtime::NativeLease,
    root::{RootSession, shift_left},
};
use kle_storybook_host::{DocumentState, WorkspaceEffectOutcome};
use std::path::PathBuf;

const COPY_ANCHOR: usize = 3;
const COPY_FOCUS: usize = 2;

struct CopyCase {
    fixture: Fixture,
    root: RootSession,
}

struct Snapshot {
    document: DocumentState,
    selected_text: String,
    disk: Vec<(PathBuf, Vec<u8>)>,
}
struct CopyCounts {
    effects: usize,
    applied: usize,
}

pub(super) fn run() -> TestResult {
    let lease = NativeLease::qualify()?;
    let mut case = CopyCase::new()?;
    let frames = [case.copy_frame(&lease, 0)?, case.copy_frame(&lease, 1)?];
    lease.publish(&frames)
}

impl CopyCase {
    fn new() -> TestResult<Self> {
        let mut fixture = Fixture::new(false)?;
        let _connected = fixture.hosts[A_SLOT].clone().with_system_clipboard();
        let mut root = fixture.session()?;
        root.focus()?;
        root.send(shift_left())?;
        let log = fixture.provider.effect_log()?;
        for outcome in log.drain() {
            assert!(matches!(outcome, WorkspaceEffectOutcome::Applied));
        }
        Ok(Self { fixture, root })
    }

    fn snapshot(&self) -> TestResult<Snapshot> {
        let document = self.fixture.hosts[A_SLOT].state();
        assert_eq!(document.text, "abc");
        assert_eq!(document.selection.anchor(), COPY_ANCHOR);
        assert_eq!(document.selection.focus(), COPY_FOCUS);
        let selected_text = document
            .text
            .get(document.selection.range())
            .ok_or("selection slice")?
            .to_owned();
        assert_eq!(selected_text, "c");
        Ok(Snapshot {
            document,
            selected_text,
            disk: self.fixture.disk()?,
        })
    }

    fn sentinel(&self, lease: &NativeLease, index: usize) -> TestResult<String> {
        let nonce = self
            .fixture
            .directory
            .path()
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("fixture nonce unavailable")?;
        let c = &lease.credentials;
        let sentinel = format!(
            "kle-d2:{}:{}:{}:{nonce}:{index}",
            c.run_id, c.run_attempt, c.session_token
        );
        assert_ne!(sentinel, "c");
        Ok(sentinel)
    }

    fn copy_frame(&mut self, lease: &NativeLease, frame_index: usize) -> TestResult<FrameEvidence> {
        lease.verify()?;
        let before = self.snapshot()?;
        let sentinel = self.sentinel(lease, frame_index)?;
        let sentinel_verified = native_clipboard::seed(sentinel.as_bytes())?;
        assert!(sentinel_verified, "native sentinel read-back mismatch");
        let log = self.fixture.provider.effect_log()?;
        assert!(log.take().is_none());
        let identity = self.root.identity()?.to_owned();
        let effects = self.root.send(vec![egui::Event::Copy])?;
        let applied = usize::from(matches!(log.take(), Some(WorkspaceEffectOutcome::Applied)));
        assert_eq!(effects, 1);
        assert_eq!(applied, 1);
        assert!(log.take().is_none());
        assert_eq!(self.root.identity()?, identity);
        self.frame_evidence(
            frame_index,
            before,
            sentinel_verified,
            CopyCounts { effects, applied },
        )
    }

    fn frame_evidence(
        &self,
        frame_index: usize,
        before: Snapshot,
        sentinel_verified: bool,
        counts: CopyCounts,
    ) -> TestResult<FrameEvidence> {
        let copy_verified = native_clipboard::matches(b"c")?;
        assert!(copy_verified, "native Copy read-back mismatch");
        let state_unchanged = self.fixture.hosts[A_SLOT].state() == before.document;
        let filesystem_unchanged = self.fixture.disk()? == before.disk;
        assert!(state_unchanged);
        assert!(filesystem_unchanged);
        Ok(FrameEvidence {
            frame_index,
            sentinel_verified,
            selection_anchor: before.document.selection.anchor(),
            selection_focus: before.document.selection.focus(),
            selected_text: before.selected_text,
            copy_verified,
            effects: counts.effects,
            applied: counts.applied,
            state_unchanged,
            filesystem_unchanged,
        })
    }
}
