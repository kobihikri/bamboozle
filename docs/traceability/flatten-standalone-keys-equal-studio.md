# flatten-standalone-keys-equal-studio

**Promise.** The standalone preset the tool makes states exactly the keys Studio's own standalone filament states. Flattening starts from Studio's default for each of the 18 options the system profile chain never states, and the standalone preset leaves out the 8 keys Studio does not save.

**Verifier.** `karma proof-filter standalone_studio_keys`, held against `fixtures/golden/polymaker-ht-pla-pro-h2c/studio-resolved-parent.json` over `fixtures/studio-system`.

| Fixture | Fires | Spares |
|---|---|---|
| `standalone_studio_keys_are_all_stated` | an option Studio states with its default left out | the keys the chain states |
| `standalone_studio_keys_are_the_only_ones` | a key written that Studio does not save | the keys Studio saves |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798556651501-86330-173), naming the 18 keys missing and the 8 keys extra.

**Mutations.** `data/mutations/flatten-standalone-keys-equal-studio.json`: no defaults layer; unsaved keys kept.

**Bound.** Both lists (`data/studio/filament-standalone-defaults.json`, `data/studio/filament-keys-not-saved.txt`) are read off one filament Studio 02.09.02.65 wrote, not off Studio's option table: an option neither that chain nor that file states is not covered, and a different Studio version may default differently. The fixture's child states its own `version`; which version Studio writes for a vendor preset is not settled here. Key sets only: values are a later step.
