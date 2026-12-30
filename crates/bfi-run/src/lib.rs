//! How bamboozle runs a task: every strategy call goes through one measuring
//! wrapper that leaves one record, as `docs/design/algorithm.md` declares.

mod measured;
mod record;

pub use measured::measured;
pub use record::Record;
