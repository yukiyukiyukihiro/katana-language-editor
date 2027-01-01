use std::{
    cell::RefCell,
    fmt,
    fs::File,
    io::{self, IoSlice, Write},
    rc::Rc,
};

pub(super) struct SharedFileWriter(pub(super) Rc<RefCell<File>>);

impl Write for SharedFileWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().write(bytes)
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.0.borrow_mut().write_all(bytes)
    }

    fn write_vectored(&mut self, buffers: &[IoSlice<'_>]) -> io::Result<usize> {
        self.0.borrow_mut().write_vectored(buffers)
    }

    fn write_fmt(&mut self, arguments: fmt::Arguments<'_>) -> io::Result<()> {
        self.0.borrow_mut().write_fmt(arguments)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.borrow_mut().flush()
    }
}
