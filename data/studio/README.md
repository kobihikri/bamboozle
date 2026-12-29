# Lists taken from Bambu Studio's source

One key per line; the flattener reads these files at build time.

| File | What it is | Where it comes from | How sure |
|---|---|---|---|
| `filament-options-with-variant.txt` | The filament keys Studio merges per extruder variant, by variant name | `filament_options_with_variant` in `src/libslic3r/PrintConfig.cpp`, branch `master` of `bambulab/BambuStudio`, read 2026-12-29 | Read from the source through a page reader that extracts text; not byte-checked, and the commit is not pinned |
| `filament-extruder-override-keys.txt` | The keys Studio replaces whole even though they are per-variant (`is_filament_extruder_override_key`) | Written from recall of `filament_extruder_override_keys`; its definition was not found in the source ranges read | Unverified |

The merge these lists feed is `DynamicPrintConfig::update_diff_values_to_child_config` in the same file: the result keeps the parent's variant list; for a listed key the child's value is written at each parent variant the child also names, unless the child's slot is `nil`; every other key is replaced whole. The check that holds all of this to Studio is the comparison against Studio's own resolution of the golden preset.
