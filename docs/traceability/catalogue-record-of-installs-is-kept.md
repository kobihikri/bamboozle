# catalogue-record-of-installs-is-kept

**Promise.** The tool keeps its own record of the filaments it installed: one file, one name on each line, each filament once and in the order installed, read back by a later run. A filament removed is forgotten and the others stand. Before any install the record names nothing.

**Why.** Unticking a profile in the catalogue removes it from Studio. Installed filaments carry Studio's own naming pattern and no marker, so the record is the only thing that says a filament is the tool's; one the user made under the same pattern is never in it.

**Verifier.** `karma proof-filter record_installed`.

| Fixture | Fires | Spares |
|---|---|---|
| `record_installed_names_are_kept_across_runs` | a noted filament lost, doubled or out of order | filaments noted once each |
| `record_installed_forgets_what_was_removed` | a forgotten filament still named, or another lost with it | filaments never forgotten |
| `record_installed_is_empty_before_any_install` | a filament named though none was noted | a record with notes |

**Red.** `test result: FAILED. 0 passed; 3 failed` (exec-1798560167333-86330-249).

**Mutations.** `data/mutations/catalogue-record-of-installs-is-kept.json`.

**Bound.** Where the record's file lives is not decided here; the command that composes the catalogue names it. Two runs changing the record at once are not guarded against: the later write stands. A record that cannot be read is read as empty, so the tool then removes nothing.
