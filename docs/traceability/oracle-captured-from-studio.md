# oracle-captured-from-studio

**State.** Open. A reference is captured; the check script and the equality are not built.

**What was captured.** `fixtures/golden/polymaker-ht-pla-pro-h2c/studio-resolved-parent.json` is the standalone filament Bambu Studio 02.09.02.65 (profile set 02.09.00.93) wrote from its Create Custom Filament dialog, method "Copy current filament type preset", printer Bambu Lab H2C 0.4 nozzle, reference preset Generic PLA, vendor Polymaker, type PLA, series "Generic PLA reference copy". No value was edited. It is Studio's own resolution of `Generic PLA @BBL H2C 0.4 nozzle`, the parent of the golden vendor preset.

**Why the parent and not the vendor preset.** The dialog's reference list offers system presets and existing custom filaments only; a vendor preset imported through Import Configs, which still inherits, is not offered. Studio has no dialog that flattens the vendor preset itself.

**What the tool gets wrong against it** (a child with no values of its own over the same parent, real system profiles):

- 18 per-variant keys keep one slot where Studio has three: a layer naming more nozzle variants than the layer below is cut to the lower layer's variants (`crates/bfi-preset/src/variants.rs`).
- 18 keys Studio writes are absent: Studio states its default for every filament option the chain never states.
- 8 keys Studio drops are kept: `description`, `type`, `instantiation`, `filament_contact_safe`, `filament_emission_safe`, `filament_ingredients_safe`, `filament_long_retractions_when_ec`, `filament_retraction_distances_when_ec`.
- Numbers are not normalised: Studio writes `12` and `10` where the profiles say `12.0` and `10.0`.
- `filament_idle_travel_cooling_enabled` is a list in Studio's file and text in the tool's.
- `filament_vendor` differs by design: the dialog's vendor.

**Bound.** `name`, `filament_id` and `filament_settings_id` follow the dialog's naming and are outside the comparison.

## The vendor preset itself, as Studio resolves it

`studio-resolved.json` is Studio 02.09.02.65's own resolution of `Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle`: the preset was imported through Import Configs, chosen as the only project filament for the H2C with a 0.4 nozzle, and the project saved. `scripts/oracle-capture.sh <project>.3mf` writes the fixture from that project: its value at every key Studio's standalone filament states, without `name`, `from` and `version`, which a project states about itself. `scripts/oracle-check.sh` holds the fixture to its manifest line and to being that preset's resolution.

**What it shows that the parent alone could not.** The vendor preset names two variants and its parent three. Studio lays the preset's values over the parent by variant name: a `nil` slot takes the parent's value for that variant, a variant the preset does not name keeps the parent's, and a value with one slot stands for every variant the preset names (`filament_flow_ratio` `["1.02","nil"]` over `["0.99","0.99","0.99"]` gives `["1.02","0.99","0.99"]`; `long_retractions_when_ec` `["0"]` over `["1","1","1"]` gives `["0","0","1"]`). Two keys the project holds at two slots, not three: `filament_long_retractions_when_cut` and `filament_retract_length_nc`.

**Bound.** A project is not a standalone filament file: it carries no `filament_id`, `inherits`, `compatible_printers` or `idle_temperature` of the filament. The reference speaks for the values, not for those keys.
