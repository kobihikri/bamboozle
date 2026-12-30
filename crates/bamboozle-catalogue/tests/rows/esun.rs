//! eSUN's row: a package shaped like the one eSUN publishes for Bambu Lab
//! printers, written here and never copied: a folder a printer, a filament
//! file paired with a process file, names spaced as unevenly as eSUN's.
//! Its sources stand beside it under `fixtures/esun/`.

use bamboozle_catalogue::Esun;
use bamboozle_run::Package;

use super::{size, stating, Row};

const PACKAGE: &[u8] = include_bytes!("../fixtures/esun/Bambu_Lab.zip");
/// What the row states, a line each: the vendor, a host of its files, the
/// printer set up, its nozzle sizes, the family of its filaments and what
/// its filament files inherit.
const STATED: &str = "eSUN
www.esun3d.com
Bambu Lab X1 Carbon
0.4 0.6 0.8
PLA
Generic PLA @BBL X1C";
/// Each filament the package holds for that printer, with how many of the
/// printer's first nozzle sizes it is published for: the first names no
/// printer, the second lists two sizes.
const FILAMENTS: [(&str, usize); 2] = [("eSUN PLA-Basic", 1), ("eSUN PLA-silk", 2)];
const BROUGHT_AS: &str = "Downloads/Bambu_Lab.zip";

pub fn row() -> Row {
    let (bytes, source) = (PACKAGE.to_vec(), BROUGHT_AS.to_string());
    let read = size(PACKAGE);
    stating(
        STATED,
        &FILAMENTS,
        (Box::new(Esun), Package { bytes, source }, read),
    )
}
