# catalogue-json-records-are-read

**Promise.** The records a JSON document lists under one key are read as their text fields, in the order listed. A field that is no text is left out; a key that lists nothing, and a document that does not read, give no record; whatever follows the JSON value is not read.

**Why.** The catalogue offers profiles for the printers set up in Studio, which Studio lists under `models` in its settings file (`BambuStudio.conf`): objects with `model`, `nozzle_diameter` and `vendor`. That file is no preset, so it is read here, in the one module family allowed to call the JSON library.

**Verifier.** `karma proof-filter json_records`.

| Fixture | Fires | Spares |
|---|---|---|
| `json_records_are_read_by_their_text_fields` | a record missing, out of order, or holding a field that is no text | text fields under their names |
| `json_records_of_nothing_listed_are_none` | a record read where the key lists nothing | an unlisted key, a key holding no list, an unreadable document |

**Red.** `test result: FAILED. 1 passed; 1 failed` (exec-1798559302981-86330-231).

**Mutations.** `data/mutations/catalogue-json-records-are-read.json`.

**Bound.** The shape of Studio's settings file was read on one machine with Studio 02.09.02.65; the fixture is written to that shape, not copied from the file, which holds account details.
