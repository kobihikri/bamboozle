# skeleton-preset-carries-values

**Promise.** A preset is one value — a name and its settings, each a list of strings — and a setting written onto it is read back by its key, while a key nobody set answers nothing.

**Verifier.** `karma proof-filter preset_value`

| Fixture | Fires | Spares |
|---|---|---|
| `preset_value_reads_back_what_was_set` | a setting written with `with` is absent when read by its key | a preset read at the key it was given |
| `preset_value_answers_nothing_for_an_unset_key` | a key nobody set answers a value | a preset carrying one other setting |

**Red.** Stamped with `with` dropping the setting: `test result: FAILED. 1 passed; 1 failed` (exec-1798548356588-86330-6).

**Bound.** Settings are lists of strings, the shape Studio's preset files hold; a setting Studio writes as a single string is carried as a list of one until the bundle reader decides how to tell the two apart.
