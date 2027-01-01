use super::ObservedFrame;

impl<T> ObservedFrame<T> {
    pub(crate) fn into_value_and_frame(self) -> (T, ObservedFrame<()>) {
        let Self {
            value,
            accesskit,
            closed,
            owner,
            context,
            completed_frame,
            pass,
            receipts,
            observations,
        } = self;
        (
            value,
            ObservedFrame {
                value: (),
                accesskit,
                closed,
                owner,
                context,
                completed_frame,
                pass,
                receipts,
                observations,
            },
        )
    }
}
