# flatten-aligns-variants-by-name

**Promise.** For the keys Studio merges per extruder variant, a layer's values are written into the preset below by variant name: the result keeps the variants of the preset below, each variant the layer also names takes the layer's value, and a variant only the preset below names keeps its value.

**Verifier.** `karma proof-filter flatten_variants`

| Fixture | Fires | Spares |
|---|---|---|
| `flatten_variants_align_by_name` | values copied by position into the wrong variant | a child listing High Flow before Standard |
| `flatten_variants_keep_unnamed` | the parent's third variant, or its value, truncated away | `Direct Drive E3D High Flow` named only by the parent |

**Red.** Stamped with every list replaced whole: `test result: FAILED. 0 passed; 2 failed` (exec-1798551228405-86330-70).

**Mutations.** `data/mutations/flatten-aligns-variants-by-name.json`: a variant matched to a slot of another name; the per-variant keys treated as whole-value keys.

**Bound.** The rule follows `DynamicPrintConfig::update_diff_values_to_child_config` and `set_only_diff` in Studio's source, as read through a text-extracting page reader; `data/studio/README.md` states how sure each list is, and the override-key list is from recall. Where Studio raises an error — a value below that has no slot per variant — this replaces the value whole instead. A side with no variant list is replaced whole, where Studio maps it to the first slot. Studio's second key set, merged two slots per variant, is taken to be empty for filaments and was not read. The comparison against Studio's own resolution is what holds all of this.
