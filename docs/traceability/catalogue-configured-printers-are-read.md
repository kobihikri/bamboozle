# catalogue-configured-printers-are-read

**Promise.** The printers set up in Studio are read from its settings file as printer preset names, `<model> <nozzle size> nozzle`, one for each nozzle of each model in the order listed. A listed record stating no model or no nozzle names no printer; settings that list no model name none.

**Verifier.** `karma proof-filter printers_configured`.

| Fixture | Fires | Spares |
|---|---|---|
| `printers_configured_are_named_as_studio_names_them` | a nozzle or model left out, or a record lacking either turned into a printer | each model with each of its nozzles |
| `printers_configured_in_no_settings_are_none` | a printer named where no model is listed | settings that list models |

**Red.** `test result: FAILED. 0 passed; 2 failed` (exec-1798559413822-86330-235).

**Mutations.** `data/mutations/catalogue-configured-printers-are-read.json`.

**Bound.** Read off one settings file (Studio 02.09.02.65, macOS), where `models` held `model`, `nozzle_diameter` as sizes joined by `;`, and `vendor`. The name pattern is the one Studio's own printer presets carry for Bambu Lab models; a vendor that names its printer presets otherwise is not covered, and whether a named preset exists among the system profiles is not checked here.
