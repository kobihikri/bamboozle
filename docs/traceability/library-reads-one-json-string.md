# library-reads-one-json-string

**Promise.** One string is read out of a JSON object by its key, whatever else the object holds; nothing is answered when the key is absent, holds something other than a string, or the bytes are no JSON object.

**Verifier.** `karma proof-filter json_text`

| Fixture | Fires | Spares |
|---|---|---|
| `json_text_reads_a_top_level_string` | the version of a profile set description answered with nothing, or with another key's string | an object whose version is a string, beside a list of objects |
| `json_text_answers_nothing_where_no_string_stands` | a list, an absent key, or a JSON list answered as a string | a key holding a string |

**Red.** Stamped with the reader answering nothing: `test result: FAILED. 1 passed; 1 failed` (exec-1798550225260-86330-58). The nothing-stands fixture passed at the red because a reader that answers nothing satisfies it; its mutation row is what shows it can fail.

**Mutations.** `data/mutations/library-reads-one-json-string.json`: the name key read in place of the asked key; an empty string answered where no string stands.

**Bound.** Only a key of the top-level object is read. Bytes that are not JSON and a key that is absent are answered alike, with nothing; a caller that must tell them apart cannot. The `version` key's name is now exported from the bundle reader for the profile library to share. The step was added to the plan mid-phase, because the profile library may reach JSON only through this crate.
