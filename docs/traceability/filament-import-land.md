# filament-import-land

**Promise.** The whole filament-import slice stands committed, by explicit
paths, and the local gate is green on exactly what was committed.

**Verifier.** `sh scripts/verdict-stands.sh`: the recorded gate verdict is
the checked-out tree's own.

**Red, then green.** Red while this note and the last lessons were not yet
committed and judged. Green once they were and the gate had run on them: `verdict-stands: green`,
after `local-ci: green` on the committed tree.

**What the slice left open, said plainly.**

- No print has been made with an installed filament.
- The checkbox screen has not been seen on Windows since 0.3.0.
- Nothing is known about Studio's cloud sync on Linux; the recorder is not
  signed in.
- The packages are not code-signed.
