# cli-verify-reads-an-import-back

**Promise.** `bambu verify filament <bundle> --studio-dir <dir>` works out again what an import of that bundle would write and holds each preset standing in the Studio folder against it. It exits 0 when every value the import wrote still stands; 1, naming the preset and the key, when one does not; 1 when the file is gone; and, with `--synced`, 1 when the `.info` beside the preset carries no cloud `setting_id`. It writes nothing but journal rows.

**Verifier.** `karma proof-filter cli_verify`

| Fixture | Fires | Spares |
|---|---|---|
| `cli_verify_names_a_reverted_value` | a changed value or a deleted file answered 0, or the changed key left unnamed | the untouched import, verified first |
| `cli_verify_demands_a_setting_id_when_asked` | an unassigned id accepted under `--synced` | the same import without the flag, and with the id assigned |

**Red.** Stamped before the verb existed: `test result: FAILED. 0 passed; 2 failed` (exec-1798554335606-86330-137).

**Mutations.** `data/mutations/cli-verify-reads-an-import-back.json`: a changed key not refused; the demand for an id inverted.

**Bound.** The design named the command `verify filament <filament name>`; it takes the bundle instead, because nothing is stored between an import and its verification and the bundle is what the expected values come from. `docs/DESIGN.md` now says so. Verification stops at the first preset that fails. Keys Studio adds to a file are not held against it; whether Studio rewrites any key the import wrote is unknown until the live step runs. Verification is the import's pipeline with a check where the installer stands, so it also needs the system profiles the import used.
