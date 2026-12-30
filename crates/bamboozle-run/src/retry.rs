use crate::event::Event;
use crate::walk::Walk;

/// Failed: shows the person why the look failed. When they ask to try
/// again the failure is dropped and the run looks again; otherwise the run
/// ends where it stands.
pub(crate) fn retry(walk: &mut Walk) -> Option<Event> {
    let (_, refusal) = walk.failed.last()?;
    let again = walk.ports.face.retry(&refusal.reason);
    again.then(|| {
        walk.failed.clear();
        Event::Retried
    })
}
