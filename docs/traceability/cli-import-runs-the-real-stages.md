# cli-import-runs-the-real-stages

**Promise.** `bambu import filament <bundle> --studio-dir <dir>` runs the real stages: the bundle is read, each preset's ancestry is found among Studio's system profiles, the preset is flattened, made standalone under the filament's own id, and written with its `.info` where Studio keeps custom filaments. A preset drawing on a profile Studio does not hold is refused by that profile's name, and nothing is written. System profiles are read from `<dir>/system` unless `--system-dir` names another folder.

**Verifier.** `karma proof-filter cli_import_real`

| Fixture | Fires | Spares |
|---|---|---|
| `cli_import_real_lands_a_standalone_preset` | a preset still naming its parent, keeping the vendor's filament id, or lacking what its ancestry stated | the golden bundle against the fixture system profiles |
| `cli_import_real_refuses_a_missing_parent` | exit 0 or a file written although no system profile is held | — the spare is the first fixture |

**Red.** Stamped against the stand-in stages, which did not know `--system-dir`: `test result: FAILED. 0 passed; 2 failed` (exec-1798553448598-86330-119).

**Mutations.** `data/mutations/cli-import-runs-the-real-stages.json`: the identity rule skipped; a refusal answered as success. The older row proving a file is written was respelled to the real installer.

**Bound.** Nothing here says the flattened values equal what Studio itself resolves: that waits on the reference captured from Studio. The profile named in the refusal is the first one missing, which for the golden bundle is the template it includes, not its parent. Not yet wired: refusing a name a system preset holds, filament ids already taken by other custom filaments, replacing an earlier import, and the check that Studio is closed. The time in `.info` is this machine's clock. The stand-in stages are gone; the two older end-to-end fixtures now run the real stages and assert what they asserted before.
