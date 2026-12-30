# cli-screen-draws-the-frame

**Promise.** The checkbox screen the tool opens in a terminal is the
framed one: a banner naming the tool and its version and what the screen
is for, the keys, and the list as a table.

**Verifier.** `sh scripts/check-screen-is-framed.sh` reads
`crates/bfi-cli/src/terminal.rs`: it draws the frame, its banner carries
the package version, and it no longer draws the bare rows. The frame's own
content is proven by `catalogue_screen_frame` and `catalogue_screen_layout`.

**Red, then green.** Red: `screen-is-framed:
crates/bfi-cli/src/terminal.rs does not draw the frame`. Green:
`screen-is-framed: ok`.

**Mutation.** By hand, the check being a script: the frame call swapped
for the table alone, then the version swapped for the name; the check
refused each, and passed again once the file was restored.

**Not covered.** No test drives a real terminal; the screen is seen on
the recording machine.
