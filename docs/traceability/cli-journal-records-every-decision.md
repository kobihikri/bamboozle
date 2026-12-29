# cli-journal-records-every-decision

**Promise.** With `--journal <file>`, every decision of an import is appended to that file as one line of JSON: `resolved` for each ancestor found (preset, parent), `identified` for each standalone preset (preset, filament id), `install` for each file written (preset, file), and `refused` (entry, reason) when the import stops. A dry run's last decision is `plan`, never `install`, and the file it names is not written. Every stage records through one journal object handed in where the stages are composed.

**Verifier.** `karma proof-filter cli_journal`

| Fixture | Fires | Spares |
|---|---|---|
| `cli_journal_rows_read_back` | a decision with no row, a written row naming no standing file, a refusal left out of the journal | — |
| `cli_journal_dry_run_writes_no_written_row` | a dry run journaled as an install, or a file standing where the plan names one | the real run in the first fixture |

**Red.** Stamped before the flag existed: `test result: FAILED. 0 passed; 2 failed` (exec-1798554046983-86330-131).

**Mutations.** `data/mutations/cli-journal-records-every-decision.json`: the refusal left unjournaled; the dry run's row given the install stage's name. Two older rows on the pipeline were respelled.

**Bound.** Decided here, not in the design: the journal is a file named by `--journal`; without the flag no journal is kept and only the plain lines on standard output remain. Rows carry no time. A row that cannot be written after the file opened turns an otherwise finished import into a refusal that says so — the presets stay installed. The rows for resolving and identifying are recorded by the command's own stage adapters, not by the shared composition in the preset crate, so a stage added there is not journaled until its adapter records it. The same journal file is appended to across runs.
