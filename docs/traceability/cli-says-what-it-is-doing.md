# cli-says-what-it-is-doing

**Promise.** The catalogue command says what it is doing: that it is
fetching the filament list, how many filaments it found for the printers
set up, each preset as it is downloaded, and at the end how many filaments
it installed and removed. These lines are written aside (standard error),
so the list and the `installed:` and `removed:` lines stay the answer. A
bare `catalogue list` says none of them: its output is the list alone.

**Verifier.** `cargo test -p bfi-cli --test cli_progress`:
`cli_progress_says_it_is_fetching_before_it_lists` and
`cli_progress_ends_with_a_summary`.

**Red, then green.** Red before the work: both tests failed. Green:
`test result: ok. 2 passed`.

**Mutation.** `data/mutations/cli-says-what-it-is-doing.json`: the fetching
line swapped for another, and the summary counting no install; each turned
its fixture red.
