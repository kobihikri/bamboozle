# library-resolves-parent-chain

**Promise.** A preset's whole ancestry is resolved by name from Studio's system profile directory and answered nearest first: each include template, then the parent, each followed by its own ancestry — so, read backwards, an include merges after its owner's parent chain and just before the owner's own values.

**Verifier.** `karma proof-filter library_chain`

| Fixture | Fires | Spares |
|---|---|---|
| `library_chain_reaches_the_root` | a chain stopping at the first parent, or any ancestor out of place | a preset shaped as the golden one, whose six ancestors end at `fdm_filament_common` |
| `library_chain_places_includes_first` | an include template listed anywhere but right behind its owner | `fdm_filament_template_direct_dual_e3d` right behind `Generic PLA @BBL H2C 0.4 nozzle` |

**Red.** Stamped with the library indexing nothing: `test result: FAILED. 0 passed; 2 failed` (exec-1798550059522-86330-49).

**Mutations.** `data/mutations/library-resolves-parent-chain.json`: an ancestor's own ancestry not followed; the parent listed ahead of the includes.

**Bound.** The golden preset has six ancestors, not the five the phase's demo line says: four parents and two include templates. Profiles are looked up by file name under `BBL/filament` of the system directory, searched through subfolders; that a profile's file is named for its preset is true of the six fixture profiles and unverified for the rest of Studio's set. A parent or include the directory does not hold, or one that does not read, ends that branch silently in this step; the next step turns it into a refusal. A source already listed is not listed twice, which also ends an inheritance loop. That an include merges after the parent chain and before the owner's values is the design's reading of Studio; the flatten phase's oracle is what holds it to Studio.
