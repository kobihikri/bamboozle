# library-own-include-is-not-followed

**Promise.** A preset being imported is resolved through its parent alone. The include templates it names itself are not laid over that parent; a system profile's includes still are.

**Why.** The golden vendor preset names the two-variant template `fdm_filament_template_direct_dual` and inherits a three-variant parent. Studio's own resolution (`studio-resolved.json`) holds the parent's values wherever the preset is silent (`filament_flow_ratio` `["1.02","0.99","0.99"]`, not the template's `0.95`), which following the preset's own template contradicts.

**Verifier.** `karma proof-filter library_own_include`.

| Fixture | Fires | Spares |
|---|---|---|
| `library_own_include_is_not_followed` | the imported preset's own template among its ancestry | a preset naming no template |
| `library_own_include_spares_the_parents_templates` | a system profile's template dropped | the imported preset's own template left out |

**Red.** `test result: FAILED. 1 passed; 1 failed` (exec-1798557862519-86330-199).

**Mutations.** `data/mutations/library-own-include-is-not-followed.json`.

**Kept.** A template the preset names itself must still be among Studio's system profiles, or the import is refused naming it; it is checked, not laid over the parent.

**Bound.** Read off one preset resolved by Studio 02.09.02.65, not from Studio's source. A preset whose own template states a key its parent chain never states is not covered by the evidence.
