# filament-import-memory

**Promise.** `docs/LESSONS.md` carries what a later session cannot work out from this tree, each under its own heading: why a correctly written preset can still be reverted at launch (the cloud's clock), what the printer makes of a custom filament, and which Studio version the resolution rules were read from.

**Verifier.** `karma proof-filter memory_record`.

| Fixture | Fires | Spares |
|---|---|---|
| `memory_record_reads_back` | any of the three lessons' headings missing from the record | the record carrying all three |

**Red.** `test result: FAILED. 0 passed; 1 failed` (exec-1798563654879), against a lessons file holding its title alone.

**Mutations.** `data/mutations/filament-import-memory.json`: each heading taken out in turn.

**Bound.** The fixture holds headings, not truth. The printer entry is recorded as *not observed*: the check on the real printer has not been done, so that lesson is a named open question, not an answer. The entries beyond the three were added because they were learnt in the same work.
