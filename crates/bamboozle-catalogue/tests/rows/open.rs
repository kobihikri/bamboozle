//! eSUN's row as the Open Filament Database publishes it: an archive shaped
//! like theirs, packed here, over the generic presets of a made-up Studio.

use bamboozle_catalogue::OpenEsun;
use bamboozle_preset::packed;
use bamboozle_run::{Generics, Package};

use super::{size, stating, Row};

/// What the row states, as eSUN's own row does.
const STATED: &str = "eSUN
api.openfilamentdatabase.org
Bambu Lab X1 Carbon
0.4 0.6 0.8
PLA
Generic PLA @Made Up";
/// Each filament with how many of the sizes it is offered at, in the order
/// packed: the first two stand on the generic PLA, which is made for two.
const FILAMENTS: [(&str, usize); 2] = [("eSUN ePLA-Matte", 2), ("eSUN PLA Stars", 2)];
/// The files as they are named, with the parent each names; the last stands
/// on a generic preset Studio has for no printer here, the one before it is
/// no preset, and the first is of another kind.
const FILES: &str = "README.txt=
eSUN 3D ePLA-Matte (OFD).json=Generic PLA Matte @System
eSUN 3D ESUN PLA Stars (OFD).json=Generic PLA @System
eSUN 3D Torn (OFD).json=
eSUN 3D ABS+ (OFD).json=Generic ABS @System";

/// The generic presets of that Studio.
pub struct Shipped(pub Vec<(String, Vec<String>)>);

impl Generics for Shipped {
    fn held(&self) -> &[(String, Vec<String>)] {
        let Self(shipped) = self;
        shipped
    }
}

/// The one generic preset, for the row's printer at its first two sizes.
fn shipped() -> Shipped {
    let stated: Vec<&str> = STATED.lines().collect();
    let [_, _, printer, sizes, _, generic] = stated.as_slice() else {
        return Shipped(Vec::new());
    };
    let sizes = sizes.split(' ').take(FILAMENTS.len());
    let printers = sizes.map(|size| format!("{printer} {size} nozzle"));
    Shipped(vec![(generic.to_string(), printers.collect())])
}

/// A file of the package: a preset with this parent, or none.
fn file((name, parent): (&str, &str)) -> (String, Vec<u8>) {
    let preset = format!(
        r#"{{"from":"User","inherits":"{parent}","name":"(OFD)","filament_vendor":["eSUN 3D"],"nozzle_temperature":["210"]}}"#
    );
    let body = [String::new(), preset][usize::from(!parent.is_empty())].clone();
    (name.to_string(), body.into_bytes())
}

pub fn row() -> Row {
    let files: Vec<(String, Vec<u8>)> = FILES
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(file)
        .collect();
    let bytes = packed(&files).unwrap_or_default();
    let (read, source) = (size(&bytes), "esun_3d.zip".to_string());
    let vendor = Box::new(OpenEsun::over(Box::new(shipped())));
    stating(
        STATED,
        &FILAMENTS,
        (vendor, Package { bytes, source }, read),
    )
}
