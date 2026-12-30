# The contracts are written, and held

**Promise.** Ten contract documents under `docs/contracts/`, 96 numbered
clauses, each naming the ledger step that owes its tests.
`sh scripts/check-contracts.sh` holds them: every document exists, every
clause id is written once, every clause is cited by a test or owed by a step
that is not done, every facade that exists names its contract above its
declaration, every test cites clauses that are written, and a test outside
the shrinking list `docs/contracts/LEGACY-TESTS` (72 files) carries a
`// contract:` line. `--tests` also refuses anything left on the legacy lists.

**Verifier.** The script. Mutants, each restored afterwards: a planted test
with no annotation, exit 1; a planted test citing `RUN-999`, exit 1 (it first
passed, because the search path matched no file; corrected and re-run); the
command's contract line removed, exit 1. The true tree is green.

**Not covered.** No command proves a test asserts what its clause says.
