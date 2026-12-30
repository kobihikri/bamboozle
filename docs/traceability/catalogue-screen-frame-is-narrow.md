# catalogue-screen-frame-is-narrow

**Promise.** Everything the checkbox screen draws above its table fits a
60-column terminal, so the banner and the keys never wrap. The keys are
taught on two lines: those that move, then those that act.

**Verifier.** `cargo test -p bfi-preset --test catalogue_screen_frame`,
`catalogue_screen_frame_keeps_its_banner_narrow`.

**Red, then green.** Red: `the widest line above the table takes Some(81)
columns`. Green: `PROOF step catalogue-screen-frame-is-narrow: PASS`.

**Mutation.** `data/mutations/catalogue-screen-frame-is-narrow.json`: both
key lines joined on one; the fixture turned red.
