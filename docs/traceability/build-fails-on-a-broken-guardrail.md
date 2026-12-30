# The build fails on a broken guardrail

Two steps, split from one: `build-fails-on-a-test-off-contract` and
`build-fails-on-an-undeclared-export`.

**Promise.** `cargo build --workspace` (and so every test run of the
workspace) fails when a test stands on no contract clause, when a facade
names no contract, when a clause is neither tested nor owed, or when a crate
exports what `docs/contracts/FACADES` does not declare. The workspace member
`bamboozle-guard` holds no code; its build script runs
`scripts/check-contracts.sh` and `scripts/check-facades.sh` from the
repository's root and fails the build with what they refused.

**Verifier.** `sh scripts/check-build-guard.sh test` and `... export`. Each
copies the tree under `target/`, builds the copy, plants the fault there,
demands the build fail, removes the plant and demands the build pass.

**Red and green.** With the build script empty both plants built. With the
contract check alone the test plant failed the build and the export plant
still built; with both checks, both fail it.

**Not covered.** A build of one crate alone (`-p <crate>`) does not build the
guard. A source archive without its repository skips the checks with a
warning, because they ask git which files exist. Coverage is deliberately not
part of the build: it is run at the close of each ledger phase.
