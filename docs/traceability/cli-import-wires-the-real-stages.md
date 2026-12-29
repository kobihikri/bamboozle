# cli-import-wires-the-real-stages

**Promise.** `bambu import filament` on the golden bundle, given leave to restart Studio, writes a preset that states every value of Studio's own resolution of that preset (`studio-resolved.json`) and names no parent.

**Verifier.** `karma proof-filter cli_import_golden`.

| Fixture | Fires | Spares |
|---|---|---|
| `cli_import_golden_equals_studio` | a stage that does not lay the preset over its real ancestry, so a value differs from Studio's | the golden bundle imported into a scratch folder against the fixture profiles |

**Red.** `test result: FAILED. 0 passed; 1 failed` (exec-1798558152806-86330-205): the command answered `--restart` with its usage.

**Mutations.** `data/mutations/cli-import-wires-the-real-stages.json`: the ancestry dropped before flattening.

**Bound.** The reference is a project Studio 02.09.02.65 saved, so it holds the values and not the filament id, `compatible_printers` or `idle_temperature`. The test writes a scratch folder, which no running Studio reads, so the restart it gives leave for never happens.
