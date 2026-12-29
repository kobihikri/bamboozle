# skeleton-installs-and-journals

**Promise.** The install stage and the journal stand as the ports `Installer` and `Journal`, and placing a preset installs it and leaves exactly one journal row naming the install stage and the preset.

**Verifier.** `karma proof-filter ports_install_journal`

| Fixture | Fires | Spares |
|---|---|---|
| `ports_install_journal_installs_the_preset` | a placed preset that never reaches the installer | a stub installer remembering what it was handed |
| `ports_install_journal_leaves_one_install_row` | an install that leaves no journal row, or a row naming another stage | a stub journal holding one row for the install stage |

**Red.** Stamped with the journal never written: `test result: FAILED. 1 passed; 1 failed` (exec-1798548577636-86330-14).

**Mutations.** `data/mutations/skeleton-installs-and-journals.json`: the install dropped; the journal row dropped.

**Bound.** The row carries a stage name and the preset; the decisions a real import records — parent resolved, id derived, file written, refusal — get their own rows in the command-line phase. An install that fails has no way to say so yet.
