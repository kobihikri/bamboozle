//! The two ports the making of a standalone preset stands on: flattening a
//! preset against the chain it inherits from, and the library that answers
//! that chain.

mod flattener;
mod profile_library;

pub use flattener::Flattener;
pub use profile_library::ProfileLibrary;
