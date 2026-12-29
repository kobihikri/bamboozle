# bundle-preset-keeps-key-order

**Promise.** A preset keeps its settings in the order they were written — a rewritten key stays where it stood, a new one goes last — and tells a setting written as a bare string from one written as a list.

**Verifier.** `karma proof-filter preset_order`

| Fixture | Fires | Spares |
|---|---|---|
| `preset_order_lists_keys_as_written` | keys answered sorted, or in any order but the one written | three keys written latest-in-the-alphabet first |
| `preset_order_rewriting_a_key_keeps_its_place` | a rewritten key moved to the end, or left with its old value | the first key rewritten |
| `preset_order_tells_text_from_list` | a list answered as text | one bare string and one list |

**Red.** Stamped with the settings held in a sorted map and every setting read as text: `test result: FAILED. 0 passed; 3 failed` (exec-1798549305802-86330-32).

**Mutations.** `data/mutations/bundle-preset-keeps-key-order.json`: a new key placed first; a rewrite dropped; every key read as text. The two rows of `skeleton-preset-carries-values` were respelled against the ordered store.

**Bound.** Lookup walks the settings in order; a preset holds a few hundred keys, so the walk is not indexed. A key holds a bare string or a list of strings and nothing else — the shapes Studio's filament presets use.
