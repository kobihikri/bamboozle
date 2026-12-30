use crate::answer::Answer;
use crate::ports::Ports;
use crate::record::Record;
use crate::refusal::Refusal;
use crate::trace::Trace;

/// Every call a run records, as `port.operation`, in the order of `Asked`.
const NAMES: &str = "locator.find locator.printers locator.is_running \
    acquisition.package catalogue.offers catalogue.preset recorder.installed \
    writer.apply writer.verify";
const BETWEEN: char = '.';

/// The calls a run makes to its ports and records.
#[derive(Clone, Copy)]
pub(crate) enum Asked {
    Find,
    Printers,
    IsRunning,
    Package,
    Offers,
    Preset,
    Installed,
    Apply,
    Verify,
}

/// Makes one call to a port and leaves one record of it: the recorder keeps
/// it and the person is shown it. The time is the clock port's, read once
/// before the call and once after. A record that cannot be kept fails the
/// call with the recorder's reason.
pub(crate) fn call<T: Trace>(
    ports: &Ports,
    asked: Asked,
    work: impl FnOnce() -> Answer<T>,
) -> Result<T, Refusal> {
    let started = ports.clock.now();
    let answer = work();
    let micros = ports.clock.now().saturating_sub(started);
    let record = recorded(ports, asked, (micros, &answer));
    let value = answer.map(|(value, _)| value);
    left(ports, &record).and(value)
}

/// The record of one call: what was asked, how long it took and how it
/// ended, with what its answer says it touched.
fn recorded<T: Trace>(ports: &Ports, asked: Asked, made: (u128, &Answer<T>)) -> Record {
    let (micros, answer) = made;
    let (port, operation) = named(asked);
    let mut record = Record {
        port,
        operation,
        strategy: strategy(ports, port),
        micros,
        bytes: answer.as_ref().map_or(u64::MIN, |(_, bytes)| *bytes),
        answered: answer.is_ok(),
        reason: answer.as_ref().err().map(|refusal| refusal.reason.clone()),
        ..Record::default()
    };
    if let Ok((value, _)) = answer {
        value.trace(&mut record);
    }
    record
}

/// The port and the operation a call goes by in its record.
fn named(asked: Asked) -> (&'static str, &'static str) {
    let name = NAMES.split_whitespace().nth(asked as usize);
    name.and_then(|name| name.split_once(BETWEEN))
        .unwrap_or_default()
}

/// The strategy the composition site named for a port; none named is empty.
fn strategy(ports: &Ports, port: &str) -> &'static str {
    let named = ports.strategies.iter().find(|(of, _)| *of == port);
    named.map(|(_, strategy)| *strategy).unwrap_or_default()
}

/// Hands the record to the recorder and shows it to the person. A record
/// the recorder cannot keep is still shown, and its refusal is answered so
/// the call fails instead of going unrecorded.
fn left(ports: &Ports, record: &Record) -> Result<(), Refusal> {
    let kept = ports.recorder.keep(record);
    ports.face.show(record);
    kept
}
