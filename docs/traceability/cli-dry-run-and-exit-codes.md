# cli-dry-run-and-exit-codes

**Promise.** `--dry-run` runs every stage but the write: it prints one `would install: <preset> into <folder>` line per preset and creates neither a file nor a folder. A refusal exits 1 with its cause on stderr, dry or not. Words that ask for no command this binary knows — an unknown flag included — exit 2 with the usage line.

**Verifier.** `karma proof-filter cli_dry_run`

| Fixture | Fires | Spares |
|---|---|---|
| `cli_dry_run_writes_nothing` | a dry run that writes a preset or creates the folder, or says nothing of its plan | — the real import is `cli_import_real_lands_a_standalone_preset` |
| `cli_dry_run_exit_codes` | a dry refusal answered 0; an unknown flag taken for a known one | — |

**Red.** Stamped before the flag existed: `test result: FAILED. 0 passed; 2 failed` (exec-1798553692062-86330-125).

**Mutations.** `data/mutations/cli-dry-run-and-exit-codes.json`: the dry run handed the real installer; any flag with a value accepted.

**Bound.** A dry run does not ask the installer what it would refuse: a name something else already holds is found only by the real run. A flag given twice takes its first value. The dry run's installer and journal are one strategy chosen where the stages are composed; no stage branches on the flag.
