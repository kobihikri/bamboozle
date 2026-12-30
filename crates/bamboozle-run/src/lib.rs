//! How bamboozle runs a task: every strategy call goes through one measuring
//! wrapper that leaves one record, and a run moves between the states of one
//! table, as `docs/design/algorithm.md` declares.

mod event;
mod machine;
mod measured;
mod record;
mod state;

pub use event::Event;
pub use machine::next;
pub use measured::measured;
pub use record::Record;
pub use state::State;
