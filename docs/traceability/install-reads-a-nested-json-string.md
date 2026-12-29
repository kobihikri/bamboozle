# install-reads-a-nested-json-string

**Promise.** One string is read out of a named section of a JSON object; an absent section, a key of another section and a top-level key all answer nothing.

**Verifier.** `karma proof-filter json_nested`

| Fixture | Fires | Spares |
|---|---|---|
| `json_nested_reads_a_string_in_a_section` | the preset folder of a configuration answered with nothing | an `app` section naming a preset folder |
| `json_nested_answers_nothing_outside_the_section` | a top-level key, another section's key, or an absent section answered as the section's own | a key the named section holds |

**Red.** Stamped with nothing ever answered: `test result: FAILED. 1 passed; 1 failed` (exec-1798551846758-86330-87). The second fixture passed at the red because nothing was answered at all; its mutation row is what shows it can fail.

**Mutations.** `data/mutations/install-reads-a-nested-json-string.json`: the section looked up in place of the key; the whole object searched in place of the section.

**Bound.** The shape — an `app` section holding `preset_folder` as a string — was read from the configuration on the proof machine, Studio 02.09.02.65, and the fixture is a cut-down stand-in. A configuration that is not one JSON object from first byte to last answers nothing; whether any Studio build appends a line after the object was not checked. The step was added to the plan because the profile-library crate reaches JSON only through this module.
