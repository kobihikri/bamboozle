# catalogue-offers-presets-for-printers-set-up

**Promise.** A vendor's index becomes what the catalogue offers: every preset the index lists for Bambu Studio that is for at least one printer set up in Studio, in the index's order, carrying its material, where the vendor keeps its file, and those of its printers that are set up. Another slicer's preset, and a preset for printers the user lacks, are not offered.

**Verifier.** `karma proof-filter catalogue_offers`.

| Fixture | Fires | Spares |
|---|---|---|
| `catalogue_offers_studio_presets_for_printers_set_up` | another slicer's preset offered, a preset for a printer not set up offered, a printer not set up named on an offer | Studio's presets for printers set up |
| `catalogue_offers_nothing_without_a_printer` | an offer made though no printer is set up | offers for printers set up |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798559821264-86330-242).

**Mutations.** `data/mutations/catalogue-offers-presets-for-printers-set-up.json`.

**Bound.** The index's shape is the one researched on 2026-12-29 (`presets[]` with `material`, `slicer`, `path`, `compatiblePrinters[].fullName`); the fixture is written to that shape, and the real index has not been read by this code. A printer is matched by its full preset name exactly, so a printer the index spells differently from Studio is not offered.
