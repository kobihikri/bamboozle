# skeleton-flattens-and-identifies

**Promise.** The flatten and identify stages stand as the ports `Flattener` and `Identity`, and composing them turns a preset and its chain into the one preset the identity stage returns.

**Verifier.** `karma proof-filter ports_flatten_identify`

| Fixture | Fires | Spares |
|---|---|---|
| `ports_flatten_identify_answers_the_identified_preset` | the flattened preset answered without passing through the identity stage | a stub identity stamping an id onto what it is handed |
| `ports_flatten_identify_flattens_against_the_chain_given` | the flattener handed a chain other than the one the pair carries | a stub flattener recording the chain's names |

**Red.** Stamped with the identity stage skipped: `test result: FAILED. 1 passed; 1 failed` (exec-1798548460591-86330-12).

**Mutations.** `data/mutations/skeleton-flattens-and-identifies.json`: the flattened preset answered in place of the identified one; the flattener handed an empty chain.

**Bound.** The ports say nothing yet about how a chain is merged or how an id is derived; those rules arrive with the flatten and identity phases.
