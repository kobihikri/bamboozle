use bamboozle_run::{next, Event, State};

const HAPPY: [Event; 7] = [
    Event::Began,
    Event::Found,
    Event::Continued,
    Event::ApprovedWhileOpen,
    Event::StudioClosed,
    Event::AllTried,
    Event::AllHeld,
];

const DOORS: [(State, Event); 3] = [
    (State::Reviewing, Event::Approved),
    (State::WaitingForStudio, Event::StudioClosed),
    (State::PartlyDone, Event::Retried),
];

fn pairs() -> impl Iterator<Item = (State, Event)> {
    State::ALL
        .into_iter()
        .flat_map(|state| Event::ALL.into_iter().map(move |event| (state, event)))
}

fn enters_applying(pair: &(State, Event)) -> bool {
    let (state, event) = *pair;
    state != State::Applying && next(state, event) == State::Applying
}

#[test]
fn machine_moves_from_the_start_to_done() {
    let end = HAPPY.into_iter().fold(State::Starting, next);
    assert_eq!(end, State::Done);
}

#[test]
fn machine_moves_into_applying_through_its_three_doors_alone() {
    let entering: Vec<(State, Event)> = pairs().filter(enters_applying).collect();
    assert_eq!(entering, DOORS);
}

#[test]
fn machine_moves_nowhere_on_an_act_the_state_does_not_offer() {
    assert_eq!(next(State::Choosing, Event::Approved), State::Choosing);
    assert_eq!(next(State::Reviewing, Event::WentBack), State::Choosing);
}

#[test]
fn machine_moves_to_left_on_quit_except_while_applying() {
    assert_eq!(next(State::Reviewing, Event::Quit), State::Left);
    assert_eq!(next(State::Applying, Event::Quit), State::Applying);
}

#[test]
fn machine_moves_nowhere_from_a_final_state() {
    let moved = pairs().any(|(state, event)| state.is_final() && next(state, event) != state);
    assert!(!moved);
}

#[test]
fn machine_moves_a_partial_failure_back_to_applying_on_retry() {
    let partly = next(State::Verifying, Event::SomeFailed);
    assert_eq!(partly, State::PartlyDone);
    assert_eq!(next(State::Looking, Event::Refused), State::Failed);
    assert_eq!(next(State::Failed, Event::Retried), State::Looking);
}
