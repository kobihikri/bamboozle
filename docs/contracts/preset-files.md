# Contract: preset files

**Facade.** What the preset crate exports for reading, flattening, making
and writing a Bambu Studio filament preset: `Preset`, `preset_from_json`,
`preset_to_json`, the small JSON readers `json_text`, `json_text_within`,
`records` (answering `Record`s), `nested_texts` and the writer `json_row`;
the port `Flattener` with its strategy `StudioFlattener`;
`filament_id` and `standalone_presets`; `offers` (answering `Offer`s) and
`chosen_for`; `Refusal`; and the keys and marks of a preset file that are
exported beside them. Nothing here touches a file system or a clock.

- **PRE-1** (catalogue-stands-on-contracts-alone) `chosen_for` makes a stored preset one for the chosen printers alone, whatever printers the vendor's file lists.
- **PRE-2** (catalogue-stands-on-contracts-alone) `chosen_for` with no printer chosen leaves a preset that is for no printer.
- **PRE-3** (catalogue-stands-on-contracts-alone) `offers` turns a vendor's list into its Bambu Studio presets for the printers set up, one `Offer` each.
- **PRE-4** (catalogue-stands-on-contracts-alone) `offers` answers nothing when no printer is set up.
- **PRE-5** (catalogue-stands-on-contracts-alone) The digest the fixtures are pinned by is the standard one: known inputs give their published digests.
- **PRE-6** (catalogue-stands-on-contracts-alone) Every fixture file holds the bytes its recorded digest names.
- **PRE-7** (catalogue-stands-on-contracts-alone) No fixture file stands outside the record of digests.
- **PRE-8** (catalogue-stands-on-contracts-alone) `StudioFlattener` flattens the golden vendor preset over Studio's profiles into exactly what Studio itself resolved.
- **PRE-9** (catalogue-stands-on-contracts-alone) A `nil` slot of a per-variant value takes what the layer below holds for that variant.
- **PRE-10** (catalogue-stands-on-contracts-alone) A `nil` slot stays `nil` where no layer below states the value.
- **PRE-11** (catalogue-stands-on-contracts-alone) Where a preset and its ancestry both state a key, the preset's value wins.
- **PRE-12** (catalogue-stands-on-contracts-alone) A key only the ancestry states is kept.
- **PRE-13** (catalogue-stands-on-contracts-alone) Per-variant values are merged by the variant's name, not by position.
- **PRE-14** (catalogue-stands-on-contracts-alone) A value of a layer that names no variants is kept as it stands.
- **PRE-15** (catalogue-stands-on-contracts-alone) A layer naming variants the layer below lacks widens every per-variant value by a slot for each.
- **PRE-16** (catalogue-stands-on-contracts-alone) A layer naming no new variant widens nothing.
- **PRE-17** (catalogue-stands-on-contracts-alone) `filament_id` is `P` and the first seven hex digits of the name's MD5, as Studio computes it.
- **PRE-18** (catalogue-stands-on-contracts-alone) `filament_id` of a name whose id is taken is computed again with a salt until it is free.
- **PRE-19** (catalogue-stands-on-contracts-alone) `standalone_presets` makes one preset per printer the flattened preset is for, each inheriting nothing and carrying the user's origin.
- **PRE-20** (catalogue-stands-on-contracts-alone) The presets `standalone_presets` makes of one filament share one filament id.
- **PRE-21** (catalogue-stands-on-contracts-alone) `nested_texts` reads, for each record a document lists under a key, the texts one of its fields lists.
- **PRE-22** (catalogue-stands-on-contracts-alone) `nested_texts` answers none where nothing is listed.
- **PRE-23** (catalogue-stands-on-contracts-alone) `json_text_within` reads one string out of a named section of a JSON object.
- **PRE-24** (catalogue-stands-on-contracts-alone) `json_text_within` answers nothing for a key that stands outside the section.
- **PRE-25** (catalogue-stands-on-contracts-alone) `records` reads the records a document lists under one key, each by its text fields.
- **PRE-26** (catalogue-stands-on-contracts-alone) `records` answers none where nothing is listed.
- **PRE-27** (catalogue-stands-on-contracts-alone) `json_row` writes one line of JSON that reads back to the values given, whatever they hold.
- **PRE-28** (catalogue-stands-on-contracts-alone) `json_row` keeps its fields in the order given.
- **PRE-29** (catalogue-stands-on-contracts-alone) `json_text` reads one top-level string out of a JSON object that is no preset.
- **PRE-30** (catalogue-stands-on-contracts-alone) `json_text` answers nothing where the key is absent or holds no string.
- **PRE-31** (catalogue-stands-on-contracts-alone) `preset_to_json` writes a preset read from a Studio file back as the same JSON.
- **PRE-32** (catalogue-stands-on-contracts-alone) `preset_to_json` writes a text as a string and a list as a list, never one as the other.
- **PRE-33** (catalogue-stands-on-contracts-alone) `preset_from_json` keeps the keys in the file's order.
- **PRE-34** (catalogue-stands-on-contracts-alone) `preset_from_json` reads a bare string as text and an array of strings as a list.
- **PRE-35** (catalogue-stands-on-contracts-alone) `preset_from_json` refuses a value that is neither a string nor a list of strings.
- **PRE-36** (catalogue-stands-on-contracts-alone) `preset_from_json` refuses what is not JSON.
- **PRE-37** (catalogue-stands-on-contracts-alone) A `Preset` lists its keys in the order they were written.
- **PRE-38** (catalogue-stands-on-contracts-alone) Writing a key again keeps its place.
- **PRE-39** (catalogue-stands-on-contracts-alone) A `Preset` tells a text value from a list value.
- **PRE-40** (catalogue-stands-on-contracts-alone) A `Preset` reads back what was set under a key.
- **PRE-41** (catalogue-stands-on-contracts-alone) A `Preset` answers nothing for a key never set.
- **PRE-42** (catalogue-stands-on-contracts-alone) A standalone preset states every key Studio's own standalone preset states.
- **PRE-43** (catalogue-stands-on-contracts-alone) A standalone preset states no key Studio's own does not.
- **PRE-44** (catalogue-stands-on-contracts-alone) A standalone preset's values equal what Studio wrote for the same filament.
- **PRE-45** (every-line-is-run-by-a-contract-test) `preset_from_json` refuses JSON that is no object.
