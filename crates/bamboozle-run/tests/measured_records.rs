use bamboozle_run::measured;

const PORT: &str = "a port under test";
const STRATEGY: &str = "a strategy under test";
const MOVED: u64 = 412;
const VALUE: &str = "what the strategy answered";
const REFUSAL: &str = "why the strategy failed";

fn answering() -> Result<(&'static str, u64), &'static str> {
    Ok((VALUE, MOVED))
}

fn failing() -> Result<(&'static str, u64), &'static str> {
    Err(REFUSAL)
}

#[test]
fn measured_records_names_the_port_and_the_strategy() {
    let (_, record) = measured((PORT, STRATEGY), answering);
    assert_eq!((record.port, record.strategy), (PORT, STRATEGY));
}

#[test]
fn measured_records_keeps_the_bytes_an_answer_moved() {
    let (result, record) = measured((PORT, STRATEGY), answering);
    assert_eq!(result, Ok(VALUE));
    assert_eq!((record.bytes, record.answered), (MOVED, true));
}

#[test]
fn measured_records_marks_a_failure_and_passes_it_on() {
    let (result, record) = measured((PORT, STRATEGY), failing);
    assert_eq!(result, Err(REFUSAL));
    assert_eq!((record.bytes, record.answered), (u64::MIN, false));
    assert_eq!(record.port, PORT);
}
