# catalogue-json-nested-texts-are-read

**Promise.** For each record a JSON document lists under a key, in order, the texts one field holds across a list nested in that record are read. A record without the list gives no text, an item lacking the field is left out, and a key that lists nothing gives no list at all.

**Why.** Polymaker's index lists, for each preset, the printers it is for as objects under `compatiblePrinters`, each with a `fullName`. Reading them here keeps the index within the one module family allowed to call the JSON library.

**Verifier.** `karma proof-filter json_nested_texts`.

| Fixture | Fires | Spares |
|---|---|---|
| `json_nested_texts_are_read_for_each_record` | a record skipped, a list out of order, an item lacking the field counted | records with their nested texts |
| `json_nested_texts_of_nothing_listed_are_none` | a list answered for a key that lists nothing | a key that lists records |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798559595187-86330-238).

**Mutations.** `data/mutations/catalogue-json-nested-texts-are-read.json`.

**Bound.** The fixture is written to the index's shape as researched on 2026-12-29, not copied from the index.
