//! What the command is composed from: the strategies of the face port.

mod choosing;
mod face_guided;
mod face_plain;
mod sentences;

pub use face_guided::Guided;
pub use face_plain::Plain;
