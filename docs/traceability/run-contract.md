# The run holds its contract

The suite is `crates/bamboozle-run/tests/run_contract.rs`. It reaches the
run through `bamboozle_run::run` alone; one stand-in,
`tests/support/script.rs`, plays every port.

| Step | Clause | Test | Red | Mutation |
|---|---|---|---|---|
| `run-fails-without-studio` | RUN-5, first half | `a_run_whose_locator_finds_no_studio_ends_failed_with_its_reason` | `0 passed; 1 failed` while the run answered its own "not yet written" | the locator's reason dropped: the test fails |
| `run-looks-before-it-chooses` | RUN-8 | `a_run_tells_whose_files_before_asking_for_them_and_reaches_choosing` | `1 passed; 1 failed` while the run stopped after finding Studio | the announcement removed: the test fails |

**Not covered yet.** RUN-5's retry, and every other clause of the run; each
is owed by the step its clause names.
