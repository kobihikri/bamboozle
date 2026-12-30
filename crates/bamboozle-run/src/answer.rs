use crate::refusal::Refusal;

/// What a port answers: the value with the bytes the call moved, or a refusal.
/// Contract: docs/contracts/run.md
pub type Answer<T> = Result<(T, u64), Refusal>;
