# bundle-preset-json-reads-in-order

**Promise.** A preset is read from Studio's JSON with its keys in the order the file wrote them, a JSON string as a bare-string setting and an array of strings as a list; a value that is neither is refused naming its key, and bytes that are no JSON object are refused.

**Verifier.** `karma proof-filter preset_json`

| Fixture | Fires | Spares |
|---|---|---|
| `preset_json_keeps_file_order` | keys re-sorted on the way in, or the preset not named by its `name` key | five keys in a non-alphabetical order |
| `preset_json_tells_text_from_list` | a JSON string read as a list, or an array read as text | one string and one array |
| `preset_json_refuses_a_value_that_is_neither` | a number accepted, or refused without naming its key | a preset of strings and lists |
| `preset_json_refuses_what_is_not_json` | plain text answered as a preset | a JSON object |

**Red.** Stamped with the reader refusing everything: `test result: FAILED. 1 passed; 3 failed` (exec-1798549328622-86330-33).

**Mutations.** `data/mutations/bundle-preset-json-reads-in-order.json`: `preserve_order` dropped from the manifest; a string read as a list; an odd value let through; a parse failure swallowed.

**Bound.** A preset missing its `name` key is read with an empty name; refusing it belongs to the bundle reader's refusals. Which value wins for a repeated key is whatever serde_json does and is not pinned. Refusals are plain text until the `Refusal` type arrives in the next steps.
