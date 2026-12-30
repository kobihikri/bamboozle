/// What can happen to a run: a person's act or a strategy's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The run began.
    Began,
    /// Studio, its printers and every vendor's offers were read.
    Found,
    /// A strategy failed or refused while looking.
    Refused,
    /// The person asked to try again.
    Retried,
    /// The person finished choosing.
    Continued,
    /// The person went back one step.
    WentBack,
    /// The person approved the plan while Studio was closed.
    Approved,
    /// The person approved the plan while Studio was running.
    ApprovedWhileOpen,
    /// Studio was seen closed.
    StudioClosed,
    /// Every change was tried.
    AllTried,
    /// The person stopped the work after the change in flight.
    Stopped,
    /// Every change was found as written.
    AllHeld,
    /// Some change failed.
    SomeFailed,
    /// The person quit.
    Quit,
}

impl Event {
    /// Every event, for a test or a table to walk.
    pub const ALL: [Event; 14] = [
        Event::Began,
        Event::Found,
        Event::Refused,
        Event::Retried,
        Event::Continued,
        Event::WentBack,
        Event::Approved,
        Event::ApprovedWhileOpen,
        Event::StudioClosed,
        Event::AllTried,
        Event::Stopped,
        Event::AllHeld,
        Event::SomeFailed,
        Event::Quit,
    ];
}
