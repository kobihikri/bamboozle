//! How a platform's Studio reaches the system's own tools.

use std::io;

/// One of the system's tools run with its arguments: whether it succeeded.
/// Contract: docs/contracts/studio-locator.md
pub type SystemTool = Box<dyn Fn(&str, &[&str]) -> io::Result<bool>>;
