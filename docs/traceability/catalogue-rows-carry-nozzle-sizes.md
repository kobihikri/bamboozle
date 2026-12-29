# catalogue-rows-carry-nozzle-sizes

**Promise.** The checkbox screen has one row for each filament and printer model, carrying the nozzle sizes the catalogue offers it for. With nothing installed the 0.4 size is on, or the first size where 0.4 is not offered. What the tool installed shows as chosen, the row ticked. Only the sizes on of ticked rows are chosen.

**Verifier.** `karma proof-filter catalogue_rows`.

| Fixture | Fires | Spares |
|---|---|---|
| `catalogue_rows_gather_a_filaments_nozzle_sizes_with_the_usual_one_on` | a size given its own row, or 0.4 not on | sizes not offered |
| `catalogue_rows_turn_the_first_size_on_where_the_usual_one_is_not_offered` | no size on where 0.4 is not offered | a row that offers 0.4 |
| `catalogue_rows_show_what_is_installed_as_chosen` | an installed size not on, the row not ticked, or 0.4 forced on beside it | rows with nothing installed |
| `catalogue_rows_choose_the_sizes_on_of_ticked_rows_alone` | an unticked row choosing its default size, or a size off chosen | the sizes on of ticked rows |

**Red.** `test result: FAILED. 0 passed; 4 failed` (exec-1798575884536), against a stand-in that answered no rows.

**Mutations.** `data/mutations/catalogue-rows-carry-nozzle-sizes.json`: every size given a new row; no stand-in where 0.4 is absent; the usual size forced on beside an installed one; every row taken as ticked.

**Bound.** A printer preset's name is split at its last space before the word nozzle; a name of another shape becomes a row with one unnamed size. Nothing draws or reads keys here, and the command does not use these rows yet. A type alias was added to the test after the red for the linter.
