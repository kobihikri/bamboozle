# catalogue-list-says-why-it-is-empty

**Promise.** A catalogue list with no row says why on the error stream: no printer is set up in the Studio folder, or the catalogue offers nothing for the printers that are.

**Verifier.** `karma proof-filter cli_catalogue_empty`.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_catalogue_empty_names_a_studio_with_no_printer` | an empty list over a Studio with no printer left unexplained | a Studio with a printer set up |
| `cli_catalogue_empty_names_a_catalogue_with_nothing_for_the_printers` | an empty offer unexplained, or blamed on a missing printer | a Studio with no printer |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798565278415).

**Mutations.** `data/mutations/catalogue-list-says-why-it-is-empty.json`: the reason said when rows stand instead of when none do; the two reasons swapped.

**Bound.** A settings file that is missing or unreadable reads as no printer set up, and is said the same way. The exit code stays a success. `choose` says the same and then waits for a line.
