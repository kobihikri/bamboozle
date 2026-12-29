# bundle-refuses-what-is-not-a-filament

**Promise.** A bundle holding a preset that is not a filament preset, a filament preset that states no version, or bytes that are no zip is refused whole — nothing is yielded — with a `Refusal` naming the entry at fault and the reason.

**Verifier.** `karma proof-filter bundle_refuses`

| Fixture | Fires | Spares |
|---|---|---|
| `bundle_refuses_non_filament_preset` | `fixtures/refused/printer-preset.bbsflmt`, whose entry carries `printer_settings_id` and no `filament_settings_id` | the golden bundle, read by `bundle_reads_golden_preset` |
| `bundle_refuses_missing_version` | `fixtures/refused/unversioned-preset.bbsflmt`, a filament preset with no `version` | the golden bundle, version 2.7.0.7 |
| `bundle_refuses_non_zip` | `fixtures/refused/plain-text.bbsflmt`, plain text under a bundle's name | the golden bundle |

**Red.** Stamped with the reader typed to refuse but checking nothing about a preset: `test result: FAILED. 1 passed; 2 failed` (exec-1798549800802-86330-43). The non-zip fixture already passed at the red, because the reader refused non-zip bytes as text before this step; its mutation row is what shows it can fail.

**Mutations.** `data/mutations/bundle-refuses-what-is-not-a-filament.json`: the filament-id demand replaced by a second version demand; the version demand replaced by a second filament-id demand; a non-zip refused under another reason.

**Bound.** A filament preset is told by carrying `filament_settings_id`; the `type` key is not consulted. The first failing entry refuses the bundle; later faults are not collected. `ZipBundleReader` still answers through its own `presets`, not the read-stage port, whose signature cannot carry a `Refusal` yet. The three refused bundles were built by hand with `zip` and are pinned in `fixtures/MANIFEST.sha256`.
