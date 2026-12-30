# catalogue-screen-is-a-table

**Promise.** The checkbox screen can be drawn as a table: a heading naming
the filament and nozzle columns, then the page of rows that holds the
cursor, every row indented and its name filled out so the nozzle boxes of
all rows stand in one column.

**Verifier.** `cargo test -p bfi-preset --test catalogue_screen_layout`:
the boxes line up, the heading stands over its columns, and the heading
and rows together keep within the height asked for.

**Red, then green.** Red against a table that drew nothing: three tests
failed. Green: `test result: ok. 3 passed`.

**Mutation.** `data/mutations/catalogue-screen-is-a-table.json`: the name
no longer filled out, the heading's gap narrowed, the page not leaving a
line for the heading; each turned its fixture red.
