# guard-command-replaces-only-when-told

**Promise.** The command hands the installer every system profile name, so a custom filament named as a system preset is refused. A custom filament that differs from what the import would write is overwritten only under `--replace`; without it the import is refused and the file is left as it stands. When a `.info` already stands beside the preset, the new one keeps its owner and cloud ids and is stamped later than the one it replaces.

**Verifier.** `karma proof-filter cli_guard`

| Fixture | Fires | Spares |
|---|---|---|
| `cli_guard_replaces_only_when_told` | an edited preset overwritten unasked, or kept although `--replace` was given | the first import into an empty folder |
| `cli_guard_refuses_a_system_name` | a file written under a system preset's name | — every other import here runs against a set holding no such name |

**Red.** Stamped before the flag and the name check were wired: `test result: FAILED. 0 passed; 2 failed` (exec-1798554981995-86330-153).

**Mutations.** `data/mutations/guard-command-replaces-only-when-told.json`: `--replace` ignored; no names reserved. One older row on the pipeline was respelled.

**Bound.** No fixture here reads the replaced `.info`: that it keeps its ids and is stamped later is proven for the library function, not through the command. A user preset of the same name that inherits from a system preset is still refused even under `--replace`. Filament ids already taken by other custom filaments are still not consulted. The command still does not check that Studio is closed.
