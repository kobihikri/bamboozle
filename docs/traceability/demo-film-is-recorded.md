# demo-film-is-recorded

**Promise.** The filament-import film exists in the repository as an
animation the README can show inline and a poster, each within its size
budget, and the superseded clip is gone.

**Verifier.** `sh scripts/check-demo-assets.sh`.

**Red, then green.** Red with the clip still there and no animation: the
check exited 1. Green: `demo-assets: animation and poster present and
within budget`.

**Mutation.** By hand, the check being a script: the poster replaced by
text of a passing size; the check answered `is not a PNG file`, and passed
again once the poster was restored.

**A defect fixed in the check.** It read the first bytes of each file
through a text search that, on macOS, does not match inside bytes that are
not text, so it refused a real PNG. It now searches them as bytes.

**How the film is made.** `scripts/demo/stage.sh` resets the recorder,
`take-tedious.sh` and `take-fast.sh` record one way each, and `edit.sh`
cuts the film from one take of each. `docs/demo/screenplay.md` records
what was filmed and what the plan asked for that was not done.
