# catalogue-screen-has-a-frame

**Promise.** The checkbox screen can be drawn as a whole frame: a banner
with a title and what the screen is about, a line teaching the keys, then
the table. The heading and the keys are faint, ticks are green, and the row
the cursor is on is bold. With too little room for all of it, the rows
alone are drawn.

**Verifier.** `cargo test -p bfi-preset --test catalogue_screen_frame`:
the banner stands above the table, the keys are taught, only the cursor's
row is bold, and a frame with almost no room still draws the cursor's row.

**Red, then green.** Red against a frame that drew nothing: four tests
failed. Green: `test result: ok. 4 passed`.

**Mutation.** `data/mutations/catalogue-screen-has-a-frame.json`: the
banner moved under the table, the keys line replaced, the bold put on
every row but the cursor's, and the short frame left empty; each turned its
fixture red.
