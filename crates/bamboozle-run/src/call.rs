use crate::answer::Answer;
use crate::ports::Ports;
use crate::record::Record;
use crate::refusal::Refusal;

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
/// before the call and once after.
pub(crate) fn call<T>(
    ports: &Ports,
    asked: Asked,
    work: impl FnOnce() -> Answer<T>,
) -> Result<T, Refusal> {
    let started = ports.clock.now();
    let answer = work();
    let micros = ports.clock.now().saturating_sub(started);
    let (port, operation) = named(asked);
    let record = Record {
        port,
        operation,
        strategy: strategy(ports, port),
        micros,
        bytes: answer.as_ref().map_or(u64::MIN, |(_, bytes)| *bytes),
        answered: answer.is_ok(),
        reason: answer.as_ref().err().map(|refusal| refusal.reason.clone()),
    };
    left(ports, &record);
    answer.map(|(value, _)| value)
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
/// the recorder cannot keep is still shown.
fn left(ports: &Ports, record: &Record) {
    let _unkept = ports.recorder.keep(record);
    ports.face.show(record);
}
