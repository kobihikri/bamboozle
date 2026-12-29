# catalogue-list-command-shows-offers

**Promise.** `bamboozle catalogue list --catalogue-dir <dir> [--studio-dir <dir>]` prints what the catalogue in that folder offers for the printers set up in Studio: one checkbox line for each filament and printer, named `<material> @<printer preset>`, ticked when the tool's own record names it. A catalogue whose index cannot be read is refused under the command's name and ends as a refusal.

**Composition.** The command reads three things once: the catalogue's index through `CatalogueSource`, Studio's settings file, and the tool's record at `bamboozle/installed.txt` under Studio's folder. Everything else is the pure catalogue logic.

**Verifier.** `karma proof-filter cli_catalogue_list`, the built command run over scratch folders.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_catalogue_list_shows_offers_with_installs_ticked` | an offer for a printer not set up shown, an install not ticked, a row missing | offers for printers set up |
| `cli_catalogue_list_refuses_a_catalogue_without_an_index` | a list printed, or a silent exit, when the catalogue cannot be read | a catalogue with its index |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798561519881). After the red the test file stopped borrowing the import tests' shared helpers, which it did not use and which the build refuses as dead code.

**Mutations.** `data/mutations/catalogue-list-command-shows-offers.json`; the usage row of `data/mutations/cli-is-called-bamboozle.json` was respelled because the usage text is now built from a list of verbs.

**Bound.** A folder is the only source this command takes so far: the vendor's site is not wired in, nothing is installed or removed, and no tick can be changed. A word after the verb that is no flag this command knows is ignored, not refused.
