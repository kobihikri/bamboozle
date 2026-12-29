# catalogue-choose-installs-and-removes

**Promise.** `bamboozle catalogue choose` shows the checkbox list, toggles the rows whose numbers are typed, and on an empty line carries the ticks out: a ticked filament the tool has not installed is fetched from the catalogue, narrowed to its printer, installed through the import's own stages and noted in the tool's record; an installed one no longer ticked is removed and forgotten.

**Verifier.** `karma proof-filter cli_catalogue_choose`.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_catalogue_choose_installs_a_ticked_filament` | a ticked filament not installed, not recorded, or not said | filaments not ticked |
| `cli_catalogue_choose_removes_an_unticked_filament` | an unticked install left standing or still recorded | installs still ticked |
| `cli_catalogue_choose_changes_nothing_without_a_tick` | a filament installed or recorded though no row was typed | rows that were typed |

**Red.** `test result: FAILED. 0 passed; 3 failed` (exec-1798563856290), the command then answering usage.

**Mutations.** `data/mutations/catalogue-choose-installs-and-removes.json`: the filaments to install inverted; the removals swapped for the installs; the unticked rows kept instead of the ticked. Four older rows were respelled to the code as it now stands.

**Bound.** The catalogue is a folder named by `--catalogue-dir`; the site source is not wired into the command. The stored preset is a copy of the one inside the golden bundle, not a file fetched from the vendor. Every preset is fetched before the first write; a write that fails midway leaves the earlier installs standing and recorded. The write is held until Studio is closed only for this system's own Studio folder, and that check exists for macOS alone. A filament of the same name that the tool did not install is refused by the installer, never replaced. What the cloud does with a removed filament is not known. One test helper was reshaped after the red to satisfy the linter, its behaviour unchanged. The usage text does not teach `choose` yet.
