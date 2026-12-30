//! The checkbox screen's rows: one for each filament and printer model,
//! carrying the nozzle sizes it is offered for. The 0.4 size is chosen until
//! the user says otherwise, and what the tool installed is shown as chosen.

use bamboozle_preset::{chosen, screen_rows, Offer};

const PLA: &str = "Maker PLA";
const ROW: &str = "Maker PLA @Bambu Lab H2C";
const WIDE: &str = "Maker PLA @Bambu Lab H2C 0.6 nozzle";

/// One offer of a filament for the H2C with these nozzle sizes.
fn offer(sizes: &[&str]) -> Offer {
    let printers = sizes
        .iter()
        .map(|size| format!("Bambu Lab H2C {size} nozzle"));
    Offer {
        material: PLA.to_string(),
        path: "preset/pla.json".to_string(),
        printers: printers.collect(),
    }
}

/// A row as a fixture reads it: its name, its tick, and its sizes with
/// whether each is on.
type Seen = (String, bool, Vec<(String, bool)>);

/// Each row as its name, its tick, and its sizes with whether each is on.
fn seen(offered: &[Offer], installed: &[String]) -> Vec<Seen> {
    let rows = screen_rows(offered, installed).into_iter();
    let plain = rows.map(|row| {
        let sizes = row.sizes.iter().map(|(size, on, _)| (size.clone(), *on));
        (row.name.clone(), row.ticked, sizes.collect())
    });
    plain.collect()
}

fn sizes(marked: &[(&str, bool)]) -> Vec<(String, bool)> {
    marked
        .iter()
        .map(|(size, on)| ((*size).to_string(), *on))
        .collect()
}

#[test]
fn catalogue_rows_gather_a_filaments_nozzle_sizes_with_the_usual_one_on() {
    let offered = [offer(&["0.2", "0.4"]), offer(&["0.6"])];

    let rows = seen(&offered, &[]);

    let expected = sizes(&[("0.2", false), ("0.4", true), ("0.6", false)]);
    assert_eq!(
        rows,
        vec![(ROW.to_string(), false, expected)],
        "one unticked row, 0.4 on"
    );
}

#[test]
fn catalogue_rows_turn_the_first_size_on_where_the_usual_one_is_not_offered() {
    let rows = seen(&[offer(&["0.6", "0.8"])], &[]);

    let expected = sizes(&[("0.6", true), ("0.8", false)]);
    assert_eq!(
        rows,
        vec![(ROW.to_string(), false, expected)],
        "the first size stands in"
    );
}

#[test]
fn catalogue_rows_show_what_is_installed_as_chosen() {
    let rows = seen(&[offer(&["0.4", "0.6"])], &[WIDE.to_string()]);

    let expected = sizes(&[("0.4", false), ("0.6", true)]);
    assert_eq!(
        rows,
        vec![(ROW.to_string(), true, expected)],
        "ticked, the installed size alone on"
    );
}

#[test]
fn catalogue_rows_choose_the_sizes_on_of_ticked_rows_alone() {
    let installed = [WIDE.to_string()];
    let offered = [offer(&["0.4", "0.6"])];

    let ticked = chosen(screen_rows(&offered, &installed));
    let unticked = chosen(screen_rows(&offered, &[]));

    let named: Vec<(&str, &[String])> = ticked
        .iter()
        .map(|(name, offer)| (name.as_str(), offer.printers.as_slice()))
        .collect();
    assert_eq!(
        named,
        [(WIDE, ["Bambu Lab H2C 0.6 nozzle".to_string()].as_slice())],
        "the size on, for its printer"
    );
    assert!(
        unticked.is_empty(),
        "a row not ticked chooses nothing, whatever size is on"
    );
}
