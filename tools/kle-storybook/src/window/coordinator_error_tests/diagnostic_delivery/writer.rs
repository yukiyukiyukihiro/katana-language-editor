use std::{
    cell::Cell,
    fs::File,
    io::{self, Write},
    rc::Rc,
};

#[derive(Default)]
pub(super) struct Counts {
    pub(super) writes: Cell<usize>,
    pub(super) flushes: Cell<usize>,
}

pub(super) struct CountedFile {
    file: File,
    counts: Rc<Counts>,
}

impl CountedFile {
    pub(super) fn new(file: File) -> (Self, Rc<Counts>) {
        let counts = Rc::new(Counts::default());
        (
            Self {
                file,
                counts: Rc::clone(&counts),
            },
            counts,
        )
    }
}

impl Write for CountedFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.counts.writes.set(self.counts.writes.get() + 1);
        self.file.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.counts.flushes.set(self.counts.flushes.get() + 1);
        self.file.flush()
    }
}
