//! The one way the window, the MCP and the phone write the log. Every write lands through the
//! store's lock as it always did; what changes is that there is one door to watch, so a check
//! that must hold for every writer has a single place to live.

use crate::Result;
use crate::event::{Event, Op};
use crate::store::Store;

pub trait Pen {
    /// One operation, as one event.
    fn write_one(&mut self, op: Op) -> Result<Event>;

    /// Several operations written together, as one batch when there is more than one.
    fn write_batch(&mut self, ops: Vec<Op>) -> Result<Vec<Event>>;

    /// A batch an undo writes, so a redo can tell it apart.
    fn write_marked(&mut self, ops: Vec<Op>, undo: bool) -> Result<Vec<Event>>;

    /// A batch marked as an undo or a redo.
    fn write_tagged(&mut self, ops: Vec<Op>, undo: bool, redo: bool) -> Result<Vec<Event>>;

    /// Writes only if `settled` still says no once the lock is held, judged against the whole log.
    fn write_unless(
        &mut self,
        ops: Vec<Op>,
        settled: impl FnOnce(&[Event]) -> bool,
    ) -> Result<Option<Vec<Event>>>;

    /// An event already made, written as it is.
    fn write_event(&mut self, event: &Event) -> Result<()>;
}

// The only place the store's own writes are called from the crates that write through a pen.
#[allow(clippy::disallowed_methods)]
impl Pen for Store {
    fn write_one(&mut self, op: Op) -> Result<Event> {
        self.append(op)
    }

    fn write_batch(&mut self, ops: Vec<Op>) -> Result<Vec<Event>> {
        self.append_batch(ops)
    }

    fn write_marked(&mut self, ops: Vec<Op>, undo: bool) -> Result<Vec<Event>> {
        self.append_batch_marked(ops, undo)
    }

    fn write_tagged(&mut self, ops: Vec<Op>, undo: bool, redo: bool) -> Result<Vec<Event>> {
        self.append_batch_tagged(ops, undo, redo)
    }

    fn write_unless(
        &mut self,
        ops: Vec<Op>,
        settled: impl FnOnce(&[Event]) -> bool,
    ) -> Result<Option<Vec<Event>>> {
        self.append_batch_unless(ops, settled)
    }

    fn write_event(&mut self, event: &Event) -> Result<()> {
        self.append_event(event)
    }
}

#[cfg(test)]
#[path = "pen_test.rs"]
mod tests;
