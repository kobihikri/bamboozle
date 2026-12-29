# catalogue-ticks-become-changes

**Promise.** The ticks become changes: a ticked filament the tool has not installed is to be installed, a filament the tool installed that is no longer ticked is to be removed, and one that is both installed and ticked is left alone. Each list keeps the order it was named in.

**Verifier.** `karma proof-filter catalogue_changes`.

| Fixture | Fires | Spares |
|---|---|---|
| `catalogue_changes_install_the_ticked_and_remove_the_unticked` | an installed filament installed again, a ticked one removed, an unticked install kept | what already matches |
| `catalogue_changes_are_none_when_ticks_match_installs` | a change asked though ticks and installs match | ticks that differ from installs |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798560430490-86330-256).

**Mutations.** `data/mutations/catalogue-ticks-become-changes.json`.

**Bound.** The installed list is the tool's own record, so a filament the user made is never in it and is never asked to be removed. Nothing here installs or removes; the command that composes the catalogue carries the changes out.
