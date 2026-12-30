//! A journal row is one line of JSON: whatever a value holds, the row stays
//! one line, reads back as it was handed in, and keeps its fields in order.

use bamboozle_preset::{json_row, json_text};

const STAGE_FIELD: &str = "stage";
const CAUSE_FIELD: &str = "cause";
const PLAIN: &str = "written";
/// A value that breaks a row written without escaping.
const AWKWARD: &str = "not \"held\"\nby Studio";
const LINE_BREAK: char = '\n';

fn row() -> String {
    json_row(&[(STAGE_FIELD, PLAIN), (CAUSE_FIELD, AWKWARD)])
}

fn read_back(row: &str, field: &str) -> Option<String> {
    json_text(row.as_bytes(), field)
}

// contract: PRE-27
#[test]
fn json_row_is_one_line_that_reads_back() {
    let row = row();

    assert!(!row.contains(LINE_BREAK), "the row is one line: {row}");
    assert_eq!(
        read_back(&row, STAGE_FIELD).as_deref(),
        Some(PLAIN),
        "a plain value reads back"
    );
    assert_eq!(
        read_back(&row, CAUSE_FIELD).as_deref(),
        Some(AWKWARD),
        "and an awkward one"
    );
}

// contract: PRE-28
#[test]
fn json_row_keeps_the_order_given() {
    let row = row();
    let alone = json_row(&[(CAUSE_FIELD, PLAIN)]);

    let stage_at = row.find(STAGE_FIELD);
    let cause_at = row.find(CAUSE_FIELD);
    assert!(
        stage_at.is_some() && stage_at < cause_at,
        "fields stand as handed in: {row}"
    );
    assert_eq!(
        read_back(&alone, CAUSE_FIELD).as_deref(),
        Some(PLAIN),
        "one field stands alone"
    );
}
