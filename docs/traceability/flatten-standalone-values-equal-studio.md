# flatten-standalone-values-equal-studio

**Promise.** Every value of the standalone preset the tool makes over the golden preset's parent equals the filament Studio itself wrote from that parent, apart from the four keys Studio's dialog fills from what was typed into it (name, filament id, settings id, vendor). To get there: a decimal number is written without trailing zeros, a key Studio writes as a list is a list even when a profile wrote one text, and a per-variant value that is nil throughout is not widened.

**Verifier.** `karma proof-filter standalone_studio_values`, held against `fixtures/golden/polymaker-ht-pla-pro-h2c/studio-resolved-parent.json` over `fixtures/studio-system`.

| Fixture | Fires | Spares |
|---|---|---|
| `standalone_studio_values_equal_what_studio_wrote` | a number left with trailing zeros, a text where Studio writes a list, a nil value widened | the four keys typed into the dialog |

**Red.** `test result: FAILED. 0 passed; 1 failed` (exec-1798556956693-86330-179), naming five keys.

**Mutations.** `data/mutations/flatten-standalone-values-equal-studio.json`: numbers left as written; no key forced to a list; nil values widened.

**Bound.** One reference file, one Studio version, one parent chain. The list of list-valued keys (`data/studio/filament-list-keys.txt`) is that file's own; a key outside it keeps the form a profile gave it. This proves the chain's resolution, not how a vendor preset's own values are laid over it: Studio offers no dialog that writes that.
