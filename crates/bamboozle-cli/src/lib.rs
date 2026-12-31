//! What the command is composed from: the strategies of the face port.

mod asking;
mod choice;
mod choosing;
mod face_guided;
mod face_plain;
mod flags;
mod keys;
mod progress;
mod seen;
mod sentences;

pub use face_guided::Guided;
pub use face_plain::Plain;
pub use flags::Flags;
