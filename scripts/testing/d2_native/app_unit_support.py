"""Small synthetic JSON only; never a native fixture or a mocked IT."""

from .native_cases import APP_ID
from .image_unit_support import images

SHA, TOKEN = "a" * 40, "kle-d2-native-synthetic"


def child():
    frames = []
    for index in range(34):
        before = 3 + index * 3
        frames.append(dict(
            frame_index=index, selection_frame=before - 1,
            copy=dict(ticket=before, passes=1, root_identity="synthetic-root",
                      presentation_revision=index, state_revision=index, binding_epoch=0,
                      consumed_once=True, event_cardinality=1),
            selection=dict(anchor=0 if index % 2 == 0 else 3,
                           focus=3 if index % 2 == 0 else 2, text="abc" if index % 2 == 0 else "c"),
            delivery=dict(applied=1, delivered_before=before, delivered_after=before + 1,
                          sink_before=before * 10, sink_after=(before + 1) * 10),
            checks=dict(sentinel_verified=True, copy_verified=True,
                        state_unchanged=True, filesystem_unchanged=True)))
    return dict(schema="kle.d3.app-native-copy.frames.v2", test_id=APP_ID, checkout_sha=SHA,
                run_id=123, run_attempt=2, session_token=TOKEN, round_count=34, frames=frames,
                images=images(),
                summary=dict(bootstrap_deliveries=1, delivered_count=103, delivered_tail=32,
                             sink_bytes=1030, claimed_frames=103, rendered_frames=103, pending_samples=0))
