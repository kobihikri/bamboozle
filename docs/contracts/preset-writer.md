# Contract: the preset writer

**Facade.** The port `bamboozle_run::PresetWriter`. Strategies: Studio's
folder, and the dry run. The same suite runs against both; for the dry run
every "is written" below reads "is reported as it would be written, and the
folder is unchanged".

- **WRI-1** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) Applying an addition writes the preset and its info file in the user's filament folder, in the form Studio itself writes.
- **WRI-2** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) Applying a removal deletes only a preset this tool installed; anything else is refused and untouched.
- **WRI-3** (writer-applies-and-verifies) An addition whose name a system preset or a preset of the user's already holds is refused, naming the holder.
- **WRI-4** (writer-applies-and-verifies) An addition written again replaces this tool's own copy and outranks the copy Studio's cloud holds.
- **WRI-5** (writer-applies-and-verifies) A write is whole or absent: an interrupted write leaves no partial file.
- **WRI-6** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) `verify(plan)` answers, per change, whether the folder now holds what the plan says.
- **WRI-7** (writer-applies-and-verifies, writer-dry-run-is-a-strategy) Each call reports the bytes written and the files created, changed and removed.
- **WRI-8** (writer-dry-run-is-a-strategy) After any sequence of calls to the dry run, the folder is byte-for-byte what it was.
- **WRI-9** (every-line-is-run-by-a-contract-test) An addition whose very preset already stands touches no file and reports none, in the writer and in the dry run alike.
- **WRI-10** (every-line-is-run-by-a-contract-test) A removal one of whose two files is already gone removes the other and is no failure.
- **WRI-11** (every-line-is-run-by-a-contract-test) A removal the disk refuses is refused, naming the file that stayed.
- **WRI-12** (every-line-is-run-by-a-contract-test) An addition whose vendor file does not read, or makes no preset of the name asked, is refused and nothing is written.
- **WRI-13** (every-line-is-run-by-a-contract-test) An addition written but not noted as this tool's own is refused saying so.
- **WRI-14** (every-line-is-run-by-a-contract-test) The parent a vendor's file inherits is found in whatever folder of Studio's filament profiles it lies.
- **WRI-15** (every-line-is-run-by-a-contract-test) A profile reached twice in a parent's ancestry is drawn on once.
- **WRI-16** (every-line-is-run-by-a-contract-test) A template a vendor's file names must be one Studio holds: an absent one is refused by name.
- **WRI-17** (every-line-is-run-by-a-contract-test) A parent that does not read, or that Studio does not hold, is refused by name, whether or not the profile set states its version.
