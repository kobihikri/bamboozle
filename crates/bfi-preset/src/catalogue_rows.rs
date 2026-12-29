//! The checkbox screen's rows: one for each filament and printer model,
//! carrying the nozzle sizes the catalogue offers it for. A size is on when
//! the tool installed it; with none installed the usual size is on, so a
//! tick alone chooses it.
//!
//! One pass over what is offered; each printer's row is looked up among the
//! rows so far, a few dozen.

use crate::catalogue_offer::Offer;

/// The nozzle size on until the user says otherwise.
const USUAL_NOZZLE: &str = "0.4";
/// How a printer preset's name ends, after its nozzle size.
const NOZZLE_WORD: &str = " nozzle";

/// One row of the screen: a filament for a printer model, whether it is
/// ticked, and each nozzle size with whether it is on and the offer that
/// installs it.
pub struct ScreenRow {
    pub name: String,
    pub ticked: bool,
    pub sizes: Vec<(String, bool, Offer)>,
}

/// The rows for what is offered, in the order offered, what is installed
/// shown as chosen.
pub fn screen_rows(offered: &[Offer], installed: &[String]) -> Vec<ScreenRow> {
    let mut rows: Vec<ScreenRow> = Vec::new();
    let each = |offer| move |printer| (offer, printer);
    let sized = offered
        .iter()
        .flat_map(|offer| offer.printers.iter().map(each(offer)));
    sized.for_each(|size| placed(&mut rows, installed, size));
    rows.into_iter().map(defaulted).collect()
}

/// One nozzle size of one offer added to its filament's row, the row made
/// first when this is its first size.
fn placed(rows: &mut Vec<ScreenRow>, installed: &[String], (offer, printer): (&Offer, &String)) {
    let (model, nozzle) = parted(printer);
    let name = format!("{} @{model}", offer.material);
    let on = installed.contains(&filament(&offer.material, printer));
    let at = rows.iter().position(|row| row.name == name);
    let at = at.unwrap_or(rows.len());
    if at == rows.len() {
        let sizes = Vec::new();
        rows.push(ScreenRow {
            name,
            ticked: false,
            sizes,
        });
    }
    let one = Offer {
        material: offer.material.clone(),
        path: offer.path.clone(),
        printers: vec![printer.clone()],
    };
    rows[at].sizes.push((nozzle.to_string(), on, one));
    rows[at].ticked |= on;
}

/// A printer preset's name as its model and its nozzle size.
fn parted(printer: &str) -> (&str, &str) {
    let bare = printer.strip_suffix(NOZZLE_WORD).unwrap_or(printer);
    bare.rsplit_once(' ').unwrap_or((bare, ""))
}

/// The name a filament is installed under for one printer preset.
fn filament(material: &str, printer: &str) -> String {
    format!("{material} @{printer}")
}

/// A row with no size on given the usual one, or its first where the usual
/// one is not offered.
fn defaulted(mut row: ScreenRow) -> ScreenRow {
    let usual = row
        .sizes
        .iter()
        .position(|(nozzle, _, _)| nozzle == USUAL_NOZZLE);
    let none_on = !row.sizes.iter().any(|(_, on, _)| *on);
    let stand_in = row.sizes.get_mut(usual.unwrap_or(usize::MIN));
    if let Some(size) = stand_in.filter(|_| none_on) {
        size.1 = true;
    }
    row
}

/// The filaments the rows choose, each named beside the offer that installs
/// it: the sizes on of the ticked rows.
pub fn chosen(rows: Vec<ScreenRow>) -> Vec<(String, Offer)> {
    let ticked = rows.into_iter().filter(|row| row.ticked);
    let on = ticked.flat_map(|row| row.sizes).filter(|(_, on, _)| *on);
    let named =
        on.map(|(_, _, offer)| (filament(&offer.material, &offer.printers.concat()), offer));
    named.collect()
}
