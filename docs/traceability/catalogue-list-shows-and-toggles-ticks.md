# catalogue-list-shows-and-toggles-ticks

**Promise.** The checkbox list is shown as one line a row: its box, ticked or clear, its number counted from one, its name. The row numbers a user types, apart by spaces, change those rows over and leave every other row as it stands. A number that names no row, and a word that is no number, change nothing.

**Why.** The owner chose a checkbox list in the terminal. Lines printed and numbers typed need no terminal library and behave the same on macOS, Windows and Linux.

**Verifier.** `karma proof-filter catalogue_list`.

| Fixture | Fires | Spares |
|---|---|---|
| `catalogue_list_shows_each_row_with_its_box_and_number` | a tick not shown, shown where there is none, a row misnumbered | rows shown as they stand |
| `catalogue_list_toggles_the_rows_typed` | a typed row not toggled, an untyped one toggled | rows not typed |
| `catalogue_list_ignores_what_names_no_row` | a row changed by a number outside the list or by a word that is no number | numbers that name rows |

**Red.** `test result: FAILED. 0 passed; 3 failed` (exec-1798560629017-86330-258).

**Mutations.** `data/mutations/catalogue-list-shows-and-toggles-ticks.json`.

**Bound.** A row typed twice on one line changes over once. No arrow keys or space bar: the list is typed, not navigated. Nothing here prints or reads; the command does.
