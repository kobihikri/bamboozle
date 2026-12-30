# Every strategy call leaves a record

**Promise.** A strategy is run through one wrapper, `bfi_run::measured`, which
answers the strategy's own result beside a record naming the port and the
strategy, the time taken in microseconds, the bytes moved and whether it
answered. A failure is passed on unchanged and recorded as one. This is the
base every strategy runs under in `docs/design/algorithm.md`.

**Verifier.** `cargo test -p bfi-run --test measured_records` — three tests:
the names, the bytes of an answer, and a failure.

**Mutations.** `data/mutations/measured-call-leaves-a-record.json`: the names
swapped, the bytes dropped, a failure recorded as an answer.

**Not covered.** The time is recorded but no test holds its value: the clock is
not yet injected.
