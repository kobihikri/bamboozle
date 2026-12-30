use std::time::Instant;

use crate::Record;

/// Runs one strategy call and answers its result beside the record of it.
///
/// `named` is the port and the strategy; `work` answers its value and the
/// bytes it moved. A failure is passed on unchanged and recorded as one.
pub fn measured<T, E>(
    named: (&'static str, &'static str),
    work: impl FnOnce() -> Result<(T, u64), E>,
) -> (Result<T, E>, Record) {
    let (port, strategy) = named;
    let started = Instant::now();
    let (result, bytes) = parted(work());
    let record = Record {
        port,
        strategy,
        micros: started.elapsed().as_micros(),
        bytes,
        answered: result.is_ok(),
        ..Record::default()
    };
    (result, record)
}

fn parted<T, E>(answer: Result<(T, u64), E>) -> (Result<T, E>, u64) {
    match answer {
        Ok((value, bytes)) => (Ok(value), bytes),
        Err(failure) => (Err(failure), u64::MIN),
    }
}
