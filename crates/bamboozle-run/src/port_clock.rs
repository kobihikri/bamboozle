/// The only source of time a run reads, so a test can hold a record's
/// duration. Contract: docs/contracts/clock-and-glyphs.md
pub trait Clock {
    /// Microseconds since a fixed moment, never going backwards.
    fn now(&self) -> u128;
}
