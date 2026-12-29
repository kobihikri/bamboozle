# catalogue-screen-moves-toggles-and-draws

**Promise.** The checkbox screen is a cursor over rows and their boxes. It moves within the rows and within the boxes of its row. A toggle changes the box under it: the filament's own tick, or a nozzle size, which ticks its filament when turned on. The page of rows holding the cursor is drawn with the cursor's box pointed at, and the rows are handed back as toggled.

**Verifier.** `karma proof-filter catalogue_screen`.

| Fixture | Fires | Spares |
|---|---|---|
| `catalogue_screen_moves_within_its_rows_and_boxes` | a cursor moved past the first or last row or the last box | moves inside the bounds |
| `catalogue_screen_toggles_the_box_under_the_cursor` | a toggle changing another box, a size turned on leaving its filament unticked, or a second toggle not undoing the first | boxes the cursor is not on |
| `catalogue_screen_draws_the_page_that_holds_the_cursor` | more rows than the page drawn, or a page without the cursor's row | rows on the cursor's page |
| `catalogue_screen_hands_back_what_was_toggled` | the rows handed back without the toggle, or another row toggled | rows never toggled |

**Red.** `test result: FAILED. 0 passed; 4 failed` (exec-1798576094739), against a stand-in that never moved or toggled.

**Mutations.** `data/mutations/catalogue-screen-moves-toggles-and-draws.json`: the box cursor pushed past the last box; a size turned on leaving its filament unticked; the first page drawn whatever the cursor's row; the filament's own toggle doing nothing.

**Bound.** Nothing reads a key or writes to a terminal here, and the command does not use the screen yet. Rows are shown a page at a time, not scrolled line by line. A line wider than the terminal is not cut here. Turning a filament's last size off leaves the filament ticked with nothing chosen.
