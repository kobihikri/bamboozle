use bamboozle_run::Offer;

use crate::rooms::BETWEEN;

/// A filament as it stands in a list: once, with every size of every printer
/// it is offered for. Each size is the offer's place, and the offer at that
/// size alone.
pub(crate) struct Shelved {
    pub(crate) material: String,
    pub(crate) family: String,
    pub(crate) slots: Vec<(usize, Offer)>,
}

impl Shelved {
    /// The printers it is for, each once.
    pub(crate) fn printers(&self) -> Vec<&str> {
        let named = self.slots.iter().map(|(_, offer)| offer.printer.as_str());
        once(named)
    }

    /// The nozzle sizes of the slots meant, by their place, each size once.
    pub(crate) fn sizes(&self, meant: impl Fn(usize) -> bool) -> String {
        let slots = self.slots.iter().enumerate();
        let slots = slots.filter(|(slot, _)| meant(*slot));
        once(slots.map(|(_, (_, offer))| size(offer))).join(BETWEEN)
    }

    /// Of each slot, whether it is installed.
    pub(crate) fn held(&self, installed: &[String]) -> Vec<bool> {
        let held = |offer: &Offer| installed.iter().any(|name| offer.names(name, size(offer)));
        self.slots.iter().map(|(_, offer)| held(offer)).collect()
    }

    /// Whether this offer is of the same filament.
    fn is(&self, offer: &Offer) -> bool {
        (&self.material, &self.family) == (&offer.material, &offer.family)
    }
}

/// These words, each where it first stands.
fn once<'a>(words: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut each = Vec::new();
    for word in words {
        if !each.contains(&word) {
            each.push(word);
        }
    }
    each
}

/// The nozzle size of an offer at one size alone.
pub(crate) fn size(offer: &Offer) -> &str {
    offer.nozzles.first().map_or("", String::as_str)
}

/// An offer at each of its sizes, alone.
fn slots(place: usize, offer: &Offer) -> impl Iterator<Item = (usize, Offer)> + '_ {
    let of = |nozzle: &String| {
        let same = offer.adapted.iter().filter(|adapted| *adapted == nozzle);
        same.cloned().collect()
    };
    let alone = move |nozzle: &String| Offer {
        nozzles: vec![nozzle.clone()],
        adapted: of(nozzle),
        ..offer.clone()
    };
    offer
        .nozzles
        .iter()
        .map(move |nozzle| (place, alone(nozzle)))
}

/// The filaments of these offers in their order, each once; or a filament for
/// each offer, where they are to stand apart.
pub(crate) fn shelved(offers: &[Offer], apart: bool) -> Vec<Shelved> {
    let mut shelf: Vec<Shelved> = Vec::new();
    for (place, offer) in offers.iter().enumerate() {
        let known = shelf.iter().position(|one| one.is(offer));
        let at = known.filter(|_| !apart).unwrap_or(shelf.len());
        if at == shelf.len() {
            shelf.push(Shelved {
                material: offer.material.clone(),
                family: offer.family.clone(),
                slots: Vec::new(),
            });
        }
        shelf[at].slots.extend(slots(place, offer));
    }
    shelf
}
