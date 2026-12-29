# flatten-child-values-override

**Promise.** Flattening lays a preset over its ancestry, farthest ancestor first: a key a nearer layer states replaces what stood below it, and a key it leaves out keeps the value from below.

**Verifier.** `karma proof-filter flatten_override`

| Fixture | Fires | Spares |
|---|---|---|
| `flatten_override_child_wins` | a parent's or root's value surviving a key the child states, or the result named for an ancestor | a key all three layers state |
| `flatten_override_parent_kept` | a key only the root states dropped because the nearer layers are silent | `fan_min_speed` stated only by the root |

**Red.** Stamped with the flattener answering the child alone: `test result: FAILED. 1 passed; 1 failed` (exec-1798550719706-86330-67). The child-wins fixture passed at the red because a child answered alone trivially wins; its mutation row is what shows it can fail.

**Mutations.** `data/mutations/flatten-child-values-override.json`: the child laid down first and the ancestors over it; the ancestors skipped.

**Bound.** Whole values replace whole values here; aligning per-variant lists by variant name and resolving `nil` are the next two steps. Every key is carried, `inherits` and `include` included; making the result standalone belongs to the identity phase. The step was taken ahead of the reference capture from Studio, which it does not read.
