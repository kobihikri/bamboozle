# demo-takes-are-scripted

**Promise.** The stage and both takes of the filament-import film are scripts
that carry every shot the screenplay names.

**Verifier.** `sh scripts/check-demo-scripts.sh`: `stage.sh`, `take-fast.sh`
and `take-tedious.sh` exist and parse, the tedious take carries shots L1 to
L9 and the fast take R1 to R3, the shared `lib.sh` records the screen, and
each take starts and ends a recording.

**Red, then green.** Red at the start: `demo-scripts: stage.sh is missing`.
Green: `demo-scripts: stage and both takes are scripted, every shot present`.

**Mutation.** With shot L7 taken out of `take-tedious.sh` the check answers
`demo-scripts: take-tedious.sh lacks shot L7` and exits 1; restored, it
exits 0.

**Seen for real.** On the recorder machine the tedious take ran from the
staged state through all nine shots and the settings window in 191 seconds.
The fast take ran through install, the checkbox screen, three ticks and
three `installed:` lines; its Studio half is scripted from the same moves
but has not yet been dry-run.
