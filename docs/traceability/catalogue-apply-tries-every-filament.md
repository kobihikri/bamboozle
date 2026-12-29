# catalogue-apply-tries-every-filament

**Promise.** A filament the tool cannot install does not stop the others. Every ticked filament is tried and every removal made; each one refused is said on standard error by its filament and printer with the reason; and the command fails when any was refused.

**Verifier.** `karma proof-filter cli_catalogue_installs_the_rest && karma proof-filter cli_catalogue_names_every`.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_catalogue_installs_the_rest_when_one_is_refused` | a filament left uninstalled because another before it was refused | refused filaments |
| `cli_catalogue_names_every_refused_filament_and_fails` | a refused filament not named, an installed one named as refused, or the command ending well | runs with nothing refused |

**Red.** Both fixtures failed against the command that stopped at the first refusal: `each refused one: bamboozle: refused — the catalogue's preset: not JSON: expected ident at line 1 column 2`, and `the good filament after two refused ones`.

**Mutations.** `data/mutations/catalogue-apply-tries-every-filament.json`: only the first change tried; a refusal named by a fixed word, not its filament.

**Bound.** A catalogue that cannot serve a ticked filament's file still stops the run before anything is written: fetching comes first and is all or nothing. The refusals come in the order tried, the last one through the command's own closing line.
