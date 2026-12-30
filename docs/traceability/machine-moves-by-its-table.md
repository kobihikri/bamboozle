# A run moves by one table

**Promise.** `bfi_run::next` answers where a run stands after an event, from
one table of moves that mirrors the state table in `docs/design/algorithm.md`.
An event a state does not offer moves nothing. A run reaches Applying, the
only state that writes, through three doors alone: the review approved, Studio
seen closed after an approval, and a retry after a partial failure. Quitting
leaves a run except while it applies or once it has ended.

**Verifier.** `cargo test -p bfi-run --test machine_moves` — six tests over
every pair of state and event.

**Mutations.** `data/mutations/machine-moves-by-its-table.json`, one per test.

**Not covered.** Nothing yet drives the machine: no strategy raises these
events and no screen shows these states.
