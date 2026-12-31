/// What can happen to a run: a person's act or a strategy's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The run began.
    Began,
    /// The person said what to do and whose filaments.
    Answered,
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
