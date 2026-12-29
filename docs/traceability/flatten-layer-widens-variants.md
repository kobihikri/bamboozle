# flatten-layer-widens-variants

**Promise.** When a layer names nozzle variants the preset below it lacks, the preset below is widened first: its variant names gain the new names, and every per-variant value holding one slot per standing variant gains a slot for each new variant, repeating its first. The layer is then written over it by variant name as before.

**Verifier.** `karma proof-filter flatten_widen`

| Fixture | Fires | Spares |
|---|---|---|
| `flatten_widen_adds_a_slot_for_each_new_variant` | a per-variant value cut to the lower layer's variants, or a nil left where the wider layer states a value | — |
| `flatten_widen_spares_a_layer_naming_no_new_variant` | a slot added although no variant is new | a layer that names a new variant |

**Red.** `test result: FAILED. 1 passed; 1 failed` (exec-1798556403662-86330-167); the sparing fixture passed before the work, as a fixture for the opposite polarity does.

**Mutations.** `data/mutations/flatten-layer-widens-variants.json`: no widening; widening for variants already named.

**Bound.** The rule is read off the standalone filament Studio wrote (`fixtures/golden/polymaker-ht-pla-pro-h2c/studio-resolved-parent.json`), not off Studio's source: there every added slot equals the first. A preset below that names no variants is not widened. Values whose slot count is not the variant count are left alone.
