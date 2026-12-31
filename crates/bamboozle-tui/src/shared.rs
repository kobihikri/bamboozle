//! A writer reached from more than one place, so that the screen can be laid
//! out anew on the writer it already has.

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

pub struct Shared<W>(Rc<RefCell<W>>);

impl<W> Shared<W> {
    pub fn of(out: W) -> Self {
        Self(Rc::new(RefCell::new(out)))
    }

    /// The same writer, once more.
    pub fn again(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<W: Write> Write for Shared<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.borrow_mut().flush()
    }
}
