# flatten-nil-takes-the-parent-value

**Promise.** In a key merged per variant, a `nil` slot leaves the value standing below for that variant; a key the chain only ever states as `nil` keeps its `nil`, and no value is invented for it.

**Verifier.** `karma proof-filter flatten_nil`

| Fixture | Fires | Spares |
|---|---|---|
| `flatten_nil_falls_back_to_parent` | the text `nil` written over the parent's value | a child stating one slot and leaving the other `nil` |
| `flatten_nil_kept_where_chain_is_silent` | a `nil` dropped or turned into a value where no layer states one | `filament_retraction_speed`, `nil` in every layer |

**Red.** Stamped with a `nil` slot written like any value: `test result: FAILED. 1 passed; 1 failed` (exec-1798551326072-86330-76). The silent-chain fixture passed at the red because nothing touched a `nil` yet; its mutation row is what shows it can fail.

**Mutations.** `data/mutations/flatten-nil-takes-the-parent-value.json`: a `nil` slot written over the value below; `nil` slots dropped from a value replaced whole.

**Bound.** This is the skip in Studio's `set_only_diff`, which leaves the destination when the source slot is nil. A `nil` therefore survives wherever the whole chain is silent, in merged keys and in keys replaced whole alike; the design's line that no `nil` may survive for a key the chain defines is met only as far as some layer states a value for that variant. Studio's command line fills remaining `nil`s from defaults; whether the window does is for the comparison against Studio's own resolution to show.
