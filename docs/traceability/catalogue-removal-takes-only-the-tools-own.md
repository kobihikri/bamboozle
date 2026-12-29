# catalogue-removal-takes-only-the-tools-own

**Promise.** Removing a filament deletes its preset and its `.info` from Studio's folder and its line from the tool's record, and only when that record names it. A filament the record does not name is refused and every file stands. A file already gone is no failure, so a removal cut short can be asked for again.

**Verifier.** `karma proof-filter removal_of_installed`.

| Fixture | Fires | Spares |
|---|---|---|
| `removal_of_installed_takes_the_filament_out` | a file of the tool's filament left, a file of another taken, the record still naming it | the user's own filament |
| `removal_of_installed_refuses_the_users_own` | a filament the record does not name removed | a filament the record names |

**Red.** `test result: FAILED. 1 passed; 1 failed` (exec-1798560316285-86330-253): the stub refused everything, so the refusal fixture passed against it; its mutation row is what shows it can fail. After the red the first fixture's expected file order was corrected to the sorted order the folder is listed in; what it demands did not change.

**Mutations.** `data/mutations/catalogue-removal-takes-only-the-tools-own.json`.

**Bound.** Files only. Not checked against a real Studio: whether a filament Studio has synced to the cloud comes back after its files are deleted while Studio is closed is not known, and is the live check this owes. The running-Studio guard is applied by the command that composes this, not here.
