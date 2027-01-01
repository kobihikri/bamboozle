/// What a preset's name says of the printers it is for begins with this.
const FOR: char = '@';
const BETWEEN: &str = " ";

/// The generic filament presets Bambu Studio ships, and which of them a
/// preset published for no printer in particular stands on.
/// Contract: docs/contracts/generics.md
pub trait Generics {
    /// Each generic preset by its name, with the printers it is for.
    fn held(&self) -> &[(String, Vec<String>)];
    /// The generic preset called as this one that is for this printer at one
    /// nozzle size; else the one called so without its last word, and so on.
    /// Linear in the presets held, for each word of the name.
    fn parent(&self, wanted: &str, printer: &str) -> Option<String> {
        let words: Vec<&str> = called(wanted).split(BETWEEN).collect();
        let shorter = (usize::MIN..words.len()).rev();
        let mut names = shorter.map(|last| words[..=last].join(BETWEEN));
        names.find_map(|name| {
            let fits = |(held, printers): &&(String, Vec<String>)| {
                called(held) == name && printers.iter().any(|listed| listed == printer)
            };
            let found = self.held().iter().find(fits);
            found.map(|(held, _)| held.clone())
        })
    }
}

/// What a preset is called, whichever printers it is for.
fn called(name: &str) -> &str {
    let called = name.split(FOR).next().unwrap_or_default();
    called.trim_end()
}
