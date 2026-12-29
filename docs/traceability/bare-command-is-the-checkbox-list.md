# bare-command-is-the-checkbox-list

**Promise.** `bamboozle` run with no verb, bare or with the catalogue's own flags alone, is `catalogue choose`: it shows the checkbox list and waits for ticks. A word or flag it does not know, and a flag with no value, still answer usage.

**Verifier.** `karma proof-filter cli_default`.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_default_is_the_checkbox_list` | the command with no verb answering usage instead of the list and its prompt | a verb that is named |
| `cli_default_leaves_an_unknown_word_to_usage` | an unknown flag, or a flag with no value, taken for the list | the catalogue's own flags with their values |

**Red.** `test result: FAILED. 1 passed; 1 failed` (exec-1798566278104): the list fixture failed; the usage fixture already held and is kept as the guard on the new rule.

**Mutations.** `data/mutations/bare-command-is-the-checkbox-list.json`: the bare command taken as the plain list; a lone unknown word accepted.

**Bound.** The fixture names a catalogue folder and a Studio folder, so the truly bare command, which reads the vendor's site and the user's own Studio, is not run by any fixture. Two older fixtures that ran the command with no word to read its usage now pass the word `help`, which it does not know. The usage text does not yet say that the verb may be left out.
