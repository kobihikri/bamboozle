# skeleton-reads-and-resolves

**Promise.** The read and resolve stages stand as the ports `BundleReader` and `ProfileLibrary`, and composing them answers every preset a bundle yields beside the chain the library resolves for it.

**Verifier.** `karma proof-filter ports_read_resolve`

| Fixture | Fires | Spares |
|---|---|---|
| `ports_read_resolve_pairs_each_preset_with_its_chain` | a preset answered without the chain the library resolved for it | a stub reader yielding one preset and a stub library answering one parent |
| `ports_read_resolve_answers_nothing_for_an_empty_bundle` | a pair answered for a bundle that yields no preset | a reader yielding one preset |

**Red.** Stamped with the library never asked: `test result: FAILED. 1 passed; 1 failed` (exec-1798548422620-86330-10).

**Mutations.** `data/mutations/skeleton-reads-and-resolves.json`: the chain replaced by an empty one; the reader's answer replaced by a preset nobody yielded.

**Bound.** Both ports answer without failing; a bundle that cannot be read and a parent that cannot be found become refusals in the bundle and library phases.
