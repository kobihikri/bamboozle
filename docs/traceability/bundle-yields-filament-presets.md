# bundle-yields-filament-presets

**Promise.** A `.bbsflmt` bundle is read from memory into the filament presets it holds: every preset JSON in any folder, never `bundle_structure.json`, each with the vendor's key order kept.

**Verifier.** `karma proof-filter bundle_reads`

| Fixture | Fires | Spares |
|---|---|---|
| `bundle_reads_golden_preset` | `bundle_structure.json` answered as a preset, or no preset at all | the golden bundle: one preset under `Polymaker/` |
| `bundle_reads_keeps_key_order` | keys re-sorted on the way in | two keys the vendor wrote in an order sorting would reverse |

**Red.** Stamped with the reader yielding nothing: `test result: FAILED. 0 passed; 2 failed` (exec-1798549504510-86330-38).

**Mutations.** `data/mutations/bundle-yields-filament-presets.json`: the bundle's own description let through as a preset; `preserve_order` dropped from the manifest.

**Bound.** `ZipBundleReader` answers through its own `presets` and does not yet stand behind the `BundleReader` port, whose signature cannot refuse; it takes the port when refusals get their type in the next step. An entry is read to at most 4 MiB and refused past it. An entry's name is used only to tell a preset from the bundle's description and to name a refusal, never as a path.
