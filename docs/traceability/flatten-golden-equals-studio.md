# flatten-golden-equals-studio

**Promise.** The golden vendor preset, flattened over the fixture system profiles and made standalone, states at every key of `studio-resolved.json` the value Studio itself resolved for that preset. Two rules were read off that reference: a layer's per-variant value with fewer slots than the layer names variants has its first slot repeated for the rest before it is laid over; and `filament_retract_length_nc` is replaced whole, not merged by variant.

**Verifier.** `karma proof-filter flatten_golden`.

| Fixture | Fires | Spares |
|---|---|---|
| `flatten_golden_equals_studio_resolved` | any reference key whose value differs from Studio's | the full golden chain |

**Red.** `test result: FAILED. 0 passed; 1 failed` (exec-1798557581192-86330-191), naming `filament_long_retractions_when_cut`, `filament_retract_length_nc`, `long_retractions_when_ec`, `retraction_distances_when_ec` (exec-1798557540439-86330-190).

**Mutations.** `data/mutations/flatten-golden-equals-studio.json`: short values no longer spread; the observed whole-value key merged by variant again.

**Bound.** Both rules are fitted to one preset resolved by one Studio version (02.09.02.65), read from a saved project and not from Studio's source. `data/studio/filament-keys-replaced-whole-observed.txt` holds a key by observation alone; why Studio treats it so is not known. The reference is a project, so it says nothing of `filament_id`, `inherits`, `compatible_printers` or `idle_temperature`.
