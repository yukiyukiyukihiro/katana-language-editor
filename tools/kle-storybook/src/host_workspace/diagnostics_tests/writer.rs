use super::TestResult;
use std::{
    cell::Cell,
    fs::File,
    io::{self, Write},
    rc::Rc,
};

pub(super) const SHORT_WRITE_BYTES: usize = 3;

#[derive(Clone, Copy)]
pub(super) enum Behavior {
    Normal,
    ReadOnly,
    Short,
    Interrupted,
    Zero,
    PrefixError,
    FlushError,
    AfterFirstAck,
}

#[derive(Default)]
pub(super) struct Counts {
    pub(super) writes: Cell<usize>,
    pub(super) flushes: Cell<usize>,
}

pub(super) struct WriterCase {
    pub(super) directory: tempfile::TempDir,
    pub(super) counts: Rc<Counts>,
    pub(super) writer: Box<dyn Write>,
}

struct ProtocolWriter {
    file: File,
    readonly: File,
    behavior: Behavior,
    counts: Rc<Counts>,
}

impl WriterCase {
    pub(super) fn new(behavior: Behavior) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("sink.log");
        let file = File::create(&path)?;
        let readonly = File::open(&path)?;
        let counts = Rc::new(Counts::default());
        let writer = Box::new(ProtocolWriter {
            file,
            readonly,
            behavior,
            counts: Rc::clone(&counts),
        });
        Ok(Self {
            directory,
            counts,
            writer,
        })
    }
}

impl Write for ProtocolWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let call = self.counts.writes.get();
        self.counts.writes.set(call + 1);
        match self.behavior {
            Behavior::ReadOnly => self.readonly.write(bytes),
            Behavior::Interrupted if call == 0 => Err(io::ErrorKind::Interrupted.into()),
            Behavior::Zero => Ok(0),
            Behavior::PrefixError if call > 0 => self.readonly.write(bytes),
            Behavior::AfterFirstAck if self.counts.flushes.get() > 0 => self.readonly.write(bytes),
            Behavior::Short | Behavior::PrefixError => self
                .file
                .write(&bytes[..bytes.len().min(SHORT_WRITE_BYTES)]),
            _ => self.file.write(bytes),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        self.counts.flushes.set(self.counts.flushes.get() + 1);
        self.file.flush()?;
        if matches!(self.behavior, Behavior::FlushError) {
            self.readonly.write_all(b"readonly refusal")?;
        }
        Ok(())
    }
}
