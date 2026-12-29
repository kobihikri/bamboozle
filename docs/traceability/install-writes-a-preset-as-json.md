# install-writes-a-preset-as-json

**Promise.** A preset is written as one JSON object with its keys in the preset's own order, four spaces a level and no line after the closing brace; a bare string is written as a string and a list as a list.

**Verifier.** `karma proof-filter json_write`

| Fixture | Fires | Spares |
|---|---|---|
| `json_write_round_trips_a_studio_file` | a shipped profile read and written back that differs by a byte | `fdm_filament_common.json`, 435 lines, holding an empty list |
| `json_write_keeps_text_and_lists_apart` | a bare string written as a one-item list | a preset holding one bare string and one one-item list of the same value |

**Red.** Stamped with empty text written: `test result: FAILED. 0 passed; 2 failed` (exec-1798552217607-86330-95).

**Mutations.** `data/mutations/install-writes-a-preset-as-json.json`: the serialiser's two-space indent left as it is; a bare string wrapped in a list.

**Bound.** The format is held against a system profile Bambu Lab ships, which is ASCII; how text outside ASCII is escaped is not exercised, and the serde-json skill still lists it as not established. A preset file Studio itself saves for a user has its keys sorted; this writer keeps the preset's order and sorts nothing, so a file it writes is rewritten in sorted order the next time Studio saves it. The four-space indent is made by widening the serialiser's two-space output line by line, which rests on a JSON string never holding a raw line break.
