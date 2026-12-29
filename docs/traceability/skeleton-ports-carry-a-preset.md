# skeleton-ports-carry-a-preset

**Promise.** One composition, `import`, walks every preset of a bundle through the five stages in order — read, resolve, flatten, identify, install — and the journal, so a stub of each hands a preset from the reader to the installer unchanged.

**Verifier.** `karma proof-filter ports_compose`

| Fixture | Fires | Spares |
|---|---|---|
| `ports_compose_carries_preset` | a stage dropped from the composition, so the installer receives nothing or the answer differs from what was read | all five stub stages composed in order |
| `ports_compose_walks_the_stages_in_order` | a stage skipped, repeated, or reached out of pipeline order | each stage reached once, the journal last |

**Red.** Stamped with the install and the journal left out of the composition: `test result: FAILED. 0 passed; 2 failed` (exec-1798548627808-86330-17).

**Mutations.** `data/mutations/skeleton-ports-carry-a-preset.json`: the placing of the identified preset dropped; the identified preset replaced by the unflattened one it came from.

**Bound.** The stages are handed over as one tuple of six, wired at a single site. No stage can refuse yet, so the composition cannot stop part-way; refusals arrive with the bundle and library phases.
