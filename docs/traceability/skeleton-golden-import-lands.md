# skeleton-golden-import-lands

**Promise.** `bambu import filament <bundle> --studio-dir <dir>` walks the golden bundle through a stub of every stage and leaves a preset file under the directory's `user/default/filament/base`; a bundle that cannot be read is refused with exit 1 and nothing written.

**Verifier.** `karma proof-filter skeleton_golden_import`

| Fixture | Fires | Spares |
|---|---|---|
| `skeleton_golden_import_writes_a_preset` | the binary refusing every invocation, or an import that exits 0 and leaves no preset file | import of the golden bundle into a scratch `--studio-dir` |
| `skeleton_golden_import_refuses_a_missing_bundle` | a bundle that is not there answered with a usage error, a success, or a written file | exit 1 and an empty scratch directory |

**Red.** Stamped with the binary refusing every invocation: `test result: FAILED. 0 passed; 2 failed` (exec-1798548971455-86330-23).

**Mutations.** `data/mutations/skeleton-golden-import-lands.json`: the preset file never written; a refusal answered with the usage exit code.

**Bound.** Every stage is a stub: the preset is named for the bundle's file name, its file holds only that name, and it lands in the `default` preset folder whoever is logged in. `--studio-dir` is required; finding Studio's own directory on each platform arrives with the install phase.
