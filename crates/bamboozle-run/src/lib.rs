//! How bamboozle runs a task: every strategy call goes through one measuring
//! wrapper that leaves one record, and a run moves between the states of one
//! table, as `docs/design/algorithm.md` declares.

mod event;
mod machine;
mod measured;
mod port_clock;
mod record;
mod state;

pub use event::Event;
pub use machine::next;
pub use measured::measured;
pub use port_clock::Clock;
pub use record::Record;
pub use state::State;
