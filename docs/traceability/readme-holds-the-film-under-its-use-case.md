# readme-holds-the-film-under-its-use-case

**Promise.** The README presents the film as the demo of one use case. It
sits under "Use cases", inside "Import vendor filament profiles", and the
README says more use cases will follow. The superseded clip is no longer
referenced, and the claim that the manual way needs one download per
filament and printer is gone.

**Verifier.** `sh scripts/check-readme-use-cases.sh`.

**Red, then green.** Red before the rewrite: the check exited 1. Green:
`readme-use-cases: the film sits under its own use case`.

**Mutation.** By hand: the sentence about more use cases removed; the
check answered `the README does not say more use cases follow`, and passed
again once it was restored.

**What the README now claims.** That importing by hand ends with the same
vendor name and values in Studio, and that the tool saves steps: nine
against four as filmed. It no longer claims a better result.
