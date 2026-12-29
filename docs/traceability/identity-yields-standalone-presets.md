# identity-yields-standalone-presets

**Promise.** A flattened preset becomes one preset per compatible printer, named `<filament> @<printer>`, with an empty parent, the user as its origin, no cloud setting id, base id or include, its settings id equal to its name, and the one id derived from the filament's name.

**Verifier.** `karma proof-filter identity_shape`

| Fixture | Fires | Spares |
|---|---|---|
| `identity_shape_is_standalone` | a parent, cloud id, base id or include left on the preset, or a name that is not the filament and the printer | a vendor preset tied to all four, compatible with two printers |
| `identity_shape_shares_one_id` | an id hashed from the preset name, or a printer left without a preset | two printers of one filament |

**Red.** Stamped with no preset produced: `test result: FAILED. 0 passed; 2 failed` (exec-1798551716970-86330-84).

**Mutations.** `data/mutations/identity-yields-standalone-presets.json`: the ties carried over; the id hashed from the vendor's preset name.

**Bound.** The filament's name is taken as what stands before ` @` in the vendor preset's name; the design calls it the bundle's material name, and a bundle that names its material elsewhere is not read here. Each preset lists only its own printer as compatible, which is this step's reading of "one preset per entry", unverified against a filament Studio created. A preset compatible with no printer yields nothing, and nothing says so yet. The function stands beside the `Identity` stage interface, which answers one preset and cannot carry several; the command-line phase is where the two meet. Three earlier tests now import the key spellings this step made the library's own.
