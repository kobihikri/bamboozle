# Contract: the recorder

**Facade.** The port `bamboozle_run::Recorder`. Strategy: the audit file.

- **REC-1** (recorder-keeps-the-audit) `keep(record)` appends one line to the audit file, and the lines stand in the order kept.
- **REC-2** (recorder-keeps-the-audit) A line carries the sequence, the time, the port, the operation, the strategy, the microseconds, the bytes in and out, the source, the destination, the outcome with its reason, and the files created, changed and removed.
- **REC-3** (recorder-keeps-the-audit) `path` answers the audit file's full path, under the user's own data folder for this system, one file per run.
- **REC-4** (recorder-keeps-the-audit) `installed(studio)` answers the presets this tool installed there, surviving across runs.
- **REC-5** (recorder-keeps-the-audit) A record that cannot be written is a failure the run sees, never a silent loss.
- **REC-6** (recorder-keeps-the-audit) Nothing personal is recorded beyond paths: no account, no host name, no user name outside a path.
- **REC-7** (recorder-tells-the-past-runs) `past` answers the runs before this one that added, removed or failed to write a filament, newest first, each with the moment it began, the names it added and removed, and why each write failed. A run that only looked, a dry run and a file that does not read are left out; none is an answer, not a refusal.
