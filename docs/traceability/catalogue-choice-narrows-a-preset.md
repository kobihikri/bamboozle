# catalogue-choice-narrows-a-preset

**Promise.** A vendor's stored preset is narrowed to the printers chosen among those it lists: every other setting stands as stored, the chosen printers keep the preset's own order, a printer it is not for is never added, and with nothing chosen it is for no printer, so nothing is installed from it.

**Why.** Polymaker stores one preset for a material and printer model, listing each nozzle's printer preset under `compatible_printers`. The import already makes one standalone filament for each printer a preset is for; narrowing the list is what turns a tick against one printer into one filament.

**Verifier.** `karma proof-filter catalogue_choice`.

| Fixture | Fires | Spares |
|---|---|---|
| `catalogue_choice_keeps_the_chosen_printers_alone` | an unchosen printer kept, or one the preset is not for added | the chosen among its own |
| `catalogue_choice_of_none_leaves_no_printer` | a printer kept though none was chosen, or another setting lost | a choice naming printers |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798560024154-86330-246).

**Mutations.** `data/mutations/catalogue-choice-narrows-a-preset.json`.

**Bound.** No stored Polymaker file has been run through this yet; whether Studio accepts a filament made from one is the live check still owed.
